# Hướng dẫn làm việc trong SFH3

## Dự án

Đây là bản port Strike Force Heroes 3 sang Rust, chạy offline trên Windows. Workspace gồm `sfh_core` (mô phỏng 30 tick/giây, không phụ thuộc Bevy), `sfh_app` (Bevy, giao diện, âm thanh, save) và `sfh_tools` (audit/mô phỏng dữ liệu). Các script Python trong `tools/` chuyển dữ liệu gốc từ `SFH3_datas/` sang `assets/derived/`.

Đọc `README.md` để biết cách chạy và kiểm tra. Dùng `docs/07-implementation-status.md` và `docs/10-source-parity-delivery.md` để xác định phần đã triển khai và giới hạn hiện tại. Các tài liệu thiết kế cũ có thể mô tả trạng thái trước khi có runtime; kiểm tra code và báo cáo mới trước khi dựa vào chúng.

## Quy tắc sửa đổi

- Giữ `SFH3_datas/` nguyên vẹn. Sửa converter trong `tools/`, sau đó tạo lại output bằng `./run.ps1 -PrepareAssets`; không vá tay file sinh ra trong `assets/derived/`.
- Giữ logic gameplay, thời gian và thứ tự sự kiện trong `sfh_core`; `sfh_app` xử lý input, trình bày, âm thanh và lưu trữ. Không để tốc độ render quyết định kết quả mô phỏng.
- Khi cần đối chiếu hành vi gốc, tìm bằng chứng trong ActionScript/SWF và ghi rõ đường dẫn nguồn. Phân biệt hành vi đã kiểm bằng test Rust với mức tương đương runtime Flash; không tuyên bố parity 100% nếu chưa có phép so trực tiếp.
- Thay đổi save/profile phải tính đến version, migration, ghi an toàn và tránh trả thưởng trùng. Không dùng profile chơi thật để thử nghiệm; truyền `--profile` trỏ tới file thử nghiệm.
- Giữ thay đổi tập trung vào yêu cầu. Cập nhật README hoặc báo cáo triển khai khi thêm tính năng hay thay đổi giới hạn đã công bố.

## Lệnh làm việc (PowerShell tại gốc repo)

```powershell
. ./tools/enter-msvc.ps1
cargo test --workspace --locked
python -m unittest discover -s tools/tests -v
python tools/validate_assets.py --report artifacts/asset-validation.json
```

Chỉ chạy bước phù hợp với phần vừa sửa; với thay đổi tài liệu, kiểm tra nội dung và đường dẫn là đủ. Chạy ứng dụng bằng `./run.ps1`; kiểm tra có ảnh và profile riêng bằng:

```powershell
./run.ps1 --smoke-test --map frigate --mode dom --frames 540 --capture artifacts/game.png --profile artifacts/test-profile.json
```

`target/`, `artifacts/`, `.tools/` và `__pycache__/` chứa output cục bộ. Không coi package cũ trong `artifacts/packages/` là bằng chứng cho source mới.
