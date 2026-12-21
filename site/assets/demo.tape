# site/assets/demo.tape — the recording behind site/assets/demo.mp4
# Run from /tmp/lsr-demo-src (the fake project the demo lists):
#   cd /tmp/lsr-demo-src && env -u NO_COLOR HOME=/tmp/lsr-demo-home \
#     vhs /home/aashmanr/rls/site/assets/demo.tape
# NO_COLOR must be stripped (this shell exports it); the fake HOME keeps
# ~/.config/lsr/config.toml out of the demo so lsr starts on auto color/icons.
# vhs has no cwd setting, so the tape must be run from the directory it lists.

Output "/home/aashmanr/rls/site/assets/demo.mp4"
Set Width 960
Set Height 540
Set FontSize 16
Set FontFamily "JetBrainsMono Nerd Font Mono"
Set Theme "Catppuccin Mocha"
Set PlaybackSpeed 1
Set WindowBar Colorful
Set Margin 14
Set MarginFill "#0d1218"
Set BorderRadius 10

# baseline long listing: perms, size, date, icons
Type "lsr -l"
Enter
Sleep 1.6s

# same, with git status colors (modified README, untracked sub/)
Type "lsr -l --git"
Enter
Sleep 1.7s

# tree view
Type "clear"
Enter
Sleep 0.4s
Type "lsr -T --depth 2 --git"
Enter
Sleep 1.9s

# theme switch: dracula, then kanagawa
Type "clear"
Enter
Sleep 0.4s
Type "lsr --theme dracula -l --git"
Enter
Sleep 1.7s
Type "lsr --theme kanagawa -l --git"
Enter
Sleep 1.7s

# finish on the light theme — the biggest visual change
Type "clear"
Enter
Sleep 0.4s
Type "lsr --theme catppuccin-latte -l --git"
Enter
Sleep 2.4s
