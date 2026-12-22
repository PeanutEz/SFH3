Strike Force Heroes 3 - Rust port

The game runs offline. Keep the "assets" folder with the game.

Start
  Windows  SFH3-Rust.exe. If no picture appears, use Play-compatible.cmd: it
           tries Vulkan, then DirectX 12, then slow software rendering.
  macOS    Open the .dmg and drag the app to Applications. This build is not
           signed by Apple: the first time, allow it in System Settings >
           Privacy & Security.
  Linux    chmod +x the .AppImage, then run it. Copying squad codes needs
           wl-clipboard, xclip or xsel.

Needs
  Windows 10 or 11, 64-bit; macOS 11 or later; Linux with glibc 2.35 or later
  (Ubuntu 22.04, Debian 12, Fedora 36). A graphics driver with Vulkan
  (Metal on macOS). 16 GB of memory is recommended.

Your progress is saved in
  Windows  %LOCALAPPDATA%\SFH3-Rust
  macOS    ~/Library/Application Support/SFH3-Rust
  Linux    $XDG_DATA_HOME/SFH3-Rust, normally ~/.local/share/SFH3-Rust
Removing the game does not delete it.
