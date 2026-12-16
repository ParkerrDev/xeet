# Xeet

Write a post for X without leaving your current window.

<details>
<summary><a name="installation"></a><b>Installation</b></summary>

Read [the installer](install.sh) before running it. It builds the Rust binary, installs it under `~/.local/bin`, links the Omarchy plugin and adds the shortcut to your bindings. Pressing Enter posts to X, so use Esc when practicing.

```sh
git clone https://github.com/ParkerrDev/xeet
cd xeet
./install.sh
xeet setup
```

Use the configuration shape printed by `xeet setup` to create `~/.config/xeet/config.toml`. Keep credentials out of Git.

</details>

<details>
<summary><a name="usage"></a><b>Usage</b></summary>

Press **Shift+Enter** to insert a line break. **Enter publishes the post.** If the request fails, the panel keeps your text and displays the error. The [panel code](omarchy/Panel.qml) shows how the shortcuts work.

In a terminal, `xeet post "Your text"` sends a real post. The demo stops at the draft.

</details>

<details>
<summary><a name="upstream"></a><b>Upstream</b></summary>

This fork builds on [Xeet](https://github.com/Sigarikafat/Xeet). The [upstream releases](https://github.com/Sigarikafat/Xeet/releases) belong to the original project.

</details>
