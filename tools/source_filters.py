"""Source SWF outer blur/glow/shadow as SVG filter primitives.

The Gaussian uses the variance of the source's repeated box blur. This keeps
source colors, strength, direction and compositing, without claiming Flash's
pixel kernel or quality rounding is identical to resvg.
"""
import math


def wrap(scene, child, rendered, p):
    for item in child.get('filters', []):
        kind = item['type']
        if kind == 6:
            continue  # ColorMatrix is handled by Scene.filter_wrapper.
        if kind not in (0, 1, 2) or item.get('inner'):
            p.UNSUPPORTED.add(f"filter type {kind} inner={item.get('inner', False)} not implemented")
            continue
        if not item.get('passes', 0):
            continue
        scene.serial += 1
        name = f'sourcefilter{scene.serial}'
        group, defs = p.element('g'), p.element('defs')
        # Source symbols often have narrow bounding boxes (lines, small text).
        # A fixed 10% region clips the very shadow being reconstructed.
        filt = p.element('filter', id=name, x='-100%', y='-100%', width='300%',
                         height='300%', color_interpolation_filters='sRGB')
        scale = math.sqrt(item['passes'] / 12)
        sx, sy = max(0, item['blur_x']) * scale, max(0, item['blur_y']) * scale
        filt.append(p.element('feGaussianBlur', **{'in': 'SourceGraphic' if kind == 1 else 'SourceAlpha'},
                              stdDeviation=f'{sx:.6g} {sy:.6g}', result='soft'))
        if kind != 1:
            if kind == 0:
                angle, distance = item['angle_radians'], item['distance']
                filt.append(p.element('feOffset', **{'in': 'soft'}, dx=math.cos(angle) * distance,
                                      dy=math.sin(angle) * distance, result='soft'))
            transfer = p.element('feComponentTransfer', **{'in': 'soft'}, result='strength')
            transfer.append(p.element('feFuncA', type='linear', slope=item['strength']))
            filt.append(transfer)
            red, green, blue, alpha = item['color_rgba']
            filt.append(p.element('feFlood', flood_color=f'#{red:02x}{green:02x}{blue:02x}',
                                  flood_opacity=alpha / 255, result='tint'))
            filt.append(p.element('feComposite', **{'in': 'tint'}, in2='strength', operator='in', result='effect'))
            if item.get('knockout'):
                filt.append(p.element('feComposite', **{'in': 'effect'}, in2='SourceAlpha',
                                      operator='out', result='effect'))
            if item.get('composite_source', True) and not item.get('knockout'):
                merge = p.element('feMerge')
                merge.append(p.element('feMergeNode', **{'in': 'effect'}))
                merge.append(p.element('feMergeNode', **{'in': 'SourceGraphic'}))
                filt.append(merge)
        defs.append(filt)
        group.append(defs)
        output = p.element('g', filter=f'url(#{name})')
        output.append(rendered)
        group.append(output)
        rendered = group
    return rendered
