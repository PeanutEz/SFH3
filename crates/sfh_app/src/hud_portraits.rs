//! Source HUD cards composite over the current framebuffer in encoded sRGB.
//! CPU work is limited to cached appearance changes; scenery stays on the GPU.
use super::*;
use bevy::{
    core_pipeline::{Core2dSystems, FullscreenShader, schedule::Core2d},
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        extract_component::{
            ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
            UniformComponentPlugin,
        },
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_asset::RenderAssets,
        render_resource::{
            binding_types::{sampler, texture_2d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::GpuImage,
        view::ViewTarget,
    },
    shader::Shader,
};
use std::sync::Arc;

pub(crate) fn active(game: &Match, menu: &Frontend) -> bool {
    game.screen == Screen::Game
        && !game.paused
        && !menu.scoreboard
        && (game.spectate.is_some()
            || game
                .world
                .units
                .get(game.world.controlled_unit)
                .is_some_and(|u| u.dead))
}

#[derive(Resource, Default)]
pub(crate) struct HudPortraitState {
    pub ready: bool,
    cards: Vec<Arc<image::RgbaImage>>,
    atlas: Handle<Image>,
}
#[derive(Resource, Clone, ExtractResource, Default)]
#[extract_app(RenderApp)]
struct AtlasImage(Handle<Image>);

#[derive(Component, Default, Clone, Copy, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
struct PortraitSettings {
    viewport: Vec4,
    centers: [Vec4; 5],
    control: UVec4,
}
#[derive(Resource, Clone)]
struct PortraitShader(Handle<Shader>);

pub(crate) struct HudPortraitPlugin;
impl Plugin for HudPortraitPlugin {
    fn build(&self, app: &mut App) {
        let shader = app
            .world_mut()
            .resource_mut::<Assets<Shader>>()
            .add(Shader::from_wgsl(
                include_str!("hud_portraits.wgsl"),
                "embedded_hud_portraits.wgsl",
            ));
        app.init_resource::<HudPortraitState>()
            .init_resource::<AtlasImage>()
            .add_plugins((
                ExtractComponentPlugin::<PortraitSettings>::default(),
                UniformComponentPlugin::<PortraitSettings>::default(),
                ExtractResourcePlugin::<AtlasImage>::default(),
            ))
            .add_systems(PostUpdate, prepare_atlas);
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .insert_resource(PortraitShader(shader))
                .add_systems(RenderStartup, init_pipeline)
                .add_systems(
                    Render,
                    prepare_bind_groups.in_set(RenderSystems::PrepareBindGroups),
                )
                .add_systems(
                    Core2d,
                    draw_cards
                        .in_set(Core2dSystems::PostProcess)
                        .after(bevy::core_pipeline::tonemapping::tonemapping),
                );
        }
    }
}

fn prepare_atlas(
    mut commands: Commands,
    game: Res<Match>,
    menu: Res<Frontend>,
    ui: Res<original_ui::OriginalUi>,
    mut state: ResMut<HudPortraitState>,
    mut atlas: ResMut<AtlasImage>,
    mut images: ResMut<Assets<Image>>,
    cameras: Query<(Entity, &Camera), With<MainCamera>>,
) {
    // HUD's Update used last frame's ready bit. Do not overlay the first
    // prepared atlas until that same ready bit suppressed the sprite path.
    let was_ready = state.ready;
    let permitted = active(&game, &menu);
    let mut cards = Vec::new();
    if permitted {
        if let Some(actors) = &ui.menu_actors {
            for (index, unit) in game
                .world
                .units
                .iter()
                .take(game.hero_ids.len().min(5))
                .enumerate()
            {
                let selected = Some(index) == game.spectate
                    || game.spectate.is_none() && index == game.world.controlled_unit;
                if let Some(card) = actors.hud_card_pixels(&unit.hero, selected) {
                    cards.push(card);
                }
            }
        }
    }
    let complete = permitted
        && !cards.is_empty()
        && cards.len() == game.hero_ids.len().min(game.world.units.len()).min(5);
    if complete {
        let changed = cards.len() != state.cards.len()
            || cards
                .iter()
                .zip(&state.cards)
                .any(|(a, b)| !Arc::ptr_eq(a, b));
        if changed {
            let mut pixels = image::RgbaImage::new(600, 120);
            for (index, card) in cards.iter().enumerate() {
                image::imageops::replace(&mut pixels, card.as_ref(), index as i64 * 120, 0);
            }
            // Unorm intentionally bypasses hardware sRGB decoding: tile bytes
            // must enter the shader in source encoded colour space.
            let image = Image::from_dynamic(
                image::DynamicImage::ImageRgba8(pixels),
                false,
                bevy::asset::RenderAssetUsages::default(),
            );
            if state.atlas == Handle::default() {
                state.atlas = images.add(image);
            } else if let Some(mut stored) = images.get_mut(&state.atlas) {
                *stored = image;
            }
            atlas.0 = state.atlas.clone();
            state.cards = cards;
        }
    }
    state.ready = complete;
    for (entity, camera) in &cameras {
        let viewport = camera
            .viewport
            .as_ref()
            .map(|vp| {
                Vec4::new(
                    vp.physical_position.x as f32,
                    vp.physical_position.y as f32,
                    vp.physical_size.x as f32,
                    vp.physical_size.y as f32,
                )
            })
            .unwrap_or(Vec4::new(0., 0., 800., 600.));
        let settings = PortraitSettings {
            viewport,
            centers: [275.6, 336.05, 396.5, 456.95, 517.55].map(|x| Vec4::new(x, 558.15, 0., 0.)),
            control: UVec4::new(
                if complete && was_ready {
                    state.cards.len() as u32
                } else {
                    0
                },
                0,
                0,
                0,
            ),
        };
        commands.entity(entity).insert(settings);
    }
}

#[derive(Resource)]
struct PortraitPipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    pipeline_id: CachedRenderPipelineId,
}
fn init_pipeline(
    mut commands: Commands,
    device: Res<RenderDevice>,
    fullscreen: Res<FullscreenShader>,
    cache: Res<PipelineCache>,
    shader: Res<PortraitShader>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "hud_portrait_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                uniform_buffer::<PortraitSettings>(true),
                texture_2d(TextureSampleType::Float { filterable: true }),
            ),
        ),
    );
    let sampler = device.create_sampler(&SamplerDescriptor {
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        ..default()
    });
    let pipeline_id = cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("hud_portrait_srgb_pipeline".into()),
        layout: vec![layout.clone()],
        vertex: fullscreen.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: shader.0.clone(),
            entry_point: Some("fragment".into()),
            targets: vec![Some(ColorTargetState {
                format: TextureFormat::Rgba8UnormSrgb,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        ..default()
    });
    commands.insert_resource(PortraitPipeline {
        layout,
        sampler,
        pipeline_id,
    });
}
#[derive(Component)]
struct PortraitBindings {
    a: (TextureViewId, BindGroup),
    b: (TextureViewId, BindGroup),
    atlas: TextureViewId,
}
fn prepare_bind_groups(
    mut commands: Commands,
    mut views: Query<(Entity, &ViewTarget, Option<&mut PortraitBindings>), With<PortraitSettings>>,
    pipeline: Option<Res<PortraitPipeline>>,
    cache: Res<PipelineCache>,
    uniforms: Res<ComponentUniforms<PortraitSettings>>,
    atlas: Res<AtlasImage>,
    gpu_images: Res<RenderAssets<GpuImage>>,
    device: Res<RenderDevice>,
) {
    let Some(pipeline) = pipeline else { return };
    let Some(binding) = uniforms.uniforms().binding() else {
        return;
    };
    let Some(image) = gpu_images.get(&atlas.0) else {
        return;
    };
    let create = |view: &TextureView| {
        (
            view.id(),
            device.create_bind_group(
                "hud_portrait_bindings",
                &cache.get_bind_group_layout(&pipeline.layout),
                &BindGroupEntries::sequential((
                    view,
                    &pipeline.sampler,
                    binding.clone(),
                    &image.texture_view,
                )),
            ),
        )
    };
    for (entity, target, previous) in &mut views {
        let a = target.main_texture_view();
        let b = target.main_texture_other_view();
        if let Some(mut previous) = previous {
            if previous.atlas != image.texture_view.id() {
                previous.a = create(a);
                previous.b = create(b);
                previous.atlas = image.texture_view.id();
            } else {
                if previous.a.0 != a.id() {
                    previous.a = create(a);
                }
                if previous.b.0 != b.id() {
                    previous.b = create(b);
                }
            }
        } else {
            commands.entity(entity).insert(PortraitBindings {
                a: create(a),
                b: create(b),
                atlas: image.texture_view.id(),
            });
        }
    }
}
fn draw_cards(
    view: ViewQuery<(
        &ViewTarget,
        &DynamicUniformIndex<PortraitSettings>,
        &PortraitSettings,
        &PortraitBindings,
    )>,
    pipeline: Option<Res<PortraitPipeline>>,
    cache: Res<PipelineCache>,
    mut context: RenderContext,
) {
    let (target, index, settings, bindings) = view.into_inner();
    if settings.control.x == 0 {
        return;
    }
    let Some(pipeline) = pipeline else { return };
    let Some(render_pipeline) = cache.get_render_pipeline(pipeline.pipeline_id) else {
        return;
    };
    let write = target.post_process_write();
    let binding = if bindings.a.0 == write.source.id() {
        &bindings.a.1
    } else {
        &bindings.b.1
    };
    let mut pass = context
        .command_encoder()
        .begin_render_pass(&RenderPassDescriptor {
            label: Some("source_hud_portraits_srgb"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: write.destination,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    pass.set_pipeline(render_pipeline);
    pass.set_bind_group(0, binding, &[index.index()]);
    pass.draw(0..3, 0..1);
}

#[cfg(test)]
mod tests {
    fn blend(background: [u8; 3], source: [u8; 4]) -> [u8; 3] {
        let alpha = source[3] as f32 / 255.;
        std::array::from_fn(|i| {
            (source[i] as f32 * alpha + background[i] as f32 * (1. - alpha)).round() as u8
        })
    }
    #[test]
    fn source_fill_composites_in_encoded_space_over_black_gray_and_red() {
        assert_eq!(blend([0, 0, 0], [0, 255, 0, 76]), [0, 76, 0]);
        assert_eq!(blend([128, 128, 128], [0, 255, 0, 76]), [90, 166, 90]);
        assert_eq!(blend([220, 10, 20], [0, 255, 0, 76]), [154, 83, 14]);
        assert_eq!(blend([220, 10, 20], [70, 110, 150, 255]), [70, 110, 150]);
        assert_eq!(blend([128, 128, 128], [70, 110, 150, 0]), [128, 128, 128]);
    }
}
