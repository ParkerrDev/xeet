# Xeet

Write a post for X without leaving your current window. Press **Super+Shift+Alt+X**, type a draft, and use **Shift+Enter** for a new line. Press **Esc** to keep the draft for later.

![The Omarchy panel adds a second line to a draft and closes without posting](docs/demo.webp)

## Installation

Read [the installer](install.sh) before running it. It builds the Rust binary, installs it under `~/.local/bin`, links the Omarchy plugin and adds the shortcut to your bindings. Pressing Enter posts to X, so use Esc when practicing.

```sh
git clone https://github.com/ParkerrDev/xeet
cd xeet
./install.sh
xeet setup
```

Use the configuration shape printed by `xeet setup` to create `~/.config/xeet/config.toml`. Keep credentials out of Git.

## Usage

Press **Shift+Enter** to insert a line break. **Enter publishes the post.** If the request fails, the panel keeps your text and displays the error. The [panel code](omarchy/Panel.qml) shows how the shortcuts work.

In a terminal, `xeet post "Your text"` sends a real post. The demo stops at the draft.

## Upstream

This fork builds on [Xeet](https://github.com/Sigarikafat/Xeet). The [upstream releases](https://github.com/Sigarikafat/Xeet/releases) belong to the original project.
