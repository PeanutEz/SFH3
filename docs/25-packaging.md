# Đóng gói cho Windows, macOS và Linux

Ngày 2026-12-22. Workflow: `.github/workflows/packages.yml`; script và file cấu hình: `packaging/`.

## Trạng thái từng bản

| Bản | Đã build | Đã chạy | Máy sạch |
|---|---|---|---|
| Windows x64, thư mục portable | Có, trên máy phát triển | Có: mở từ thư mục khác, vào được đoạn mở đầu | Chưa |
| Windows x64, file zip và bộ cài Inno Setup | Chưa, chờ chạy CI | Chưa | Chưa |
| macOS universal `.dmg` | Chưa, chờ chạy CI | Chưa | Chưa |
| Linux x64 `.AppImage` | Chưa, chờ chạy CI | Chưa; CI sẽ mở thử bằng Mesa (render phần mềm) | Chưa |

Workflow chưa chạy lần nào. Phần code riêng của macOS và Linux cũng chưa được biên dịch.

## Cách chạy

Trên GitHub: Actions → Packages → Run workflow, hoặc đẩy một tag `v*`. Nút Run workflow chỉ hiện khi file workflow đã có trên nhánh chính. Mỗi hệ điều hành chạy fmt, clippy, test rồi mới đóng gói. File kết quả nằm ở mục Artifacts và tự xóa sau 3 ngày. Workflow **không** tạo bản phát hành công khai, vì quyền phân phối hình và âm thanh của SFH3 chưa rõ (F-05).

## Yêu cầu trên máy người chơi

| | Tối thiểu | Cần có |
|---|---|---|
| Windows | Windows 10 64-bit | Driver có Vulkan. Không có thì dùng `Play-compatible.cmd` (DirectX 12, sau đó là render phần mềm). C runtime đã gắn vào file exe |
| macOS | 11 | Metal; máy Intel hoặc Apple silicon |
| Linux | glibc 2.35 (Ubuntu 22.04, Debian 12, Fedora 36) | Driver Vulkan, ALSA (`libasound.so.2`), X11 hoặc Wayland, `libxkbcommon`. Copy/paste mã đội cần `wl-clipboard`, `xclip` hoặc `xsel` |

Các mốc tối thiểu này lấy từ cấu hình build, chưa thử trên đúng phiên bản đó. Về RAM: game dùng 4,3 GB khi ổn định, đỉnh 5,1–5,6 GB; chưa thử máy 8 GB.

## Ký số

- **Windows:** chưa ký, SmartScreen sẽ cảnh báo. Cần chứng chỉ code signing (OV, EV hoặc dịch vụ ký của Microsoft) để ký `SFH3-Rust.exe` và bộ cài.
- **macOS:** chỉ có chữ ký ad-hoc, Gatekeeper sẽ chặn lần mở đầu. Cần tài khoản Apple Developer, chứng chỉ Developer ID và bước notarize.
- **Linux:** không bắt buộc.

## Tài nguyên trong gói

Game không đọc file SVG nào; đó là đầu vào của bộ chuyển đổi. Bỏ 3,1 GB SVG thì gói Windows đã giải nén còn 567 MB, nén lại khoảng 442 MB. `package.ps1` cũng bỏ SVG.

GitHub giới hạn dung lượng artifact theo gói tài khoản. Ba hệ điều hành cộng lại khoảng 1.7 GB (Windows có hai file), nên repo riêng tư dùng gói miễn phí có thể vượt hạn mức.
