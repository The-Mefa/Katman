<p align="center">
  <img src="docs/cover-en.png" alt="Katman: give every job its own desktop" width="100%">
</p>

<p align="center"><b>English</b> · <a href="README.tr.md">Türkçe</a></p>

Katman lets you have more than one desktop on Windows, each with its own files, icon layout and wallpaper. The name is Turkish for "layer".

<p align="center">
  <img src="docs/demo.gif" alt="Switching between desktops" width="800">
</p>

## Why I made this

My desktop was full. I tried opening a new one from Task View, but the same icons showed up there too. All I wanted was an empty desktop, with the old one a click away. I couldn't find that, so I made Katman.

## Install

Download `Katman.exe` from [Releases](../../releases), put it in a folder where it can stay, and open it. That's it.

The file isn't signed, so Windows may warn you the first time. If that bothers you, the code is right here and you can [build it yourself](#building-it).

## What it does

- Click a layer and that desktop opens. When you come back, your icons are where you left them.
- Drag a file onto a layer to move it there.
- Pick a different wallpaper for each desktop.
- Want OBS to open when you switch to "Video"? It can do that.
- Switch with `Ctrl+Alt+Shift+digit` if you like.
- There are 32 languages to choose from. It starts in the one Windows uses.

It uses about 2 MB of memory while open.

<table>
  <tr>
    <td width="50%"><img src="docs/desk-en.png" alt="Settings of one desktop"></td>
    <td width="50%"><img src="docs/scripts.png" alt="Katman in Arabic, Japanese, Hindi and Russian"></td>
  </tr>
</table>

## Questions

**Can it mess up my files?**
Switching doesn't move any files. Each desktop is just a folder, and Katman tells Windows which one to show. Your original desktop stays where it always was.

**Why do some icons show up on every desktop?**
Those are shortcuts shared by everyone who uses the computer. Windows shows them everywhere.

**Do my open windows change too?**
No, your windows and the taskbar stay the same.

**Does it work on Windows 10?**
I don't know, I've only tried it on Windows 11. Let me know if you test it.

**How do I remove it?**
Go back to your main desktop and turn off keyboard shortcuts if you use them. Take anything you want to keep out of `%USERPROFILE%\Katman`. Then delete that folder, `Katman.exe` and the Start menu shortcut.

**Katman won't open and I'm stuck on another desktop.**
Your files are still there. In Registry Editor, go to `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders`, set `Desktop` to `%USERPROFILE%\Desktop`, then sign out and back in.

## Found a bad translation?

Quite possible, most of them haven't been checked by a native speaker. Fix the file in [`diller`](diller) and send it over, I'd be glad to have it.

## Building it

You need [Rust](https://rustup.rs) and the Visual Studio C++ build tools. Then run `derle.cmd`.

## License

Katman is free for everyone. Use it at home, at school or at work, change it, share it. Just don't sell it.

The details are in [LICENSE](LICENSE) (MIT + Commons Clause).

Made by **The.Mefa**
