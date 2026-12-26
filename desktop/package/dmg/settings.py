# How the disk image looks. Used by dmgbuild. Opening the app from here shows its own installer (src/setup.rs).
import os

app = defines["app"]  # noqa: F821
files = [app]
icon = os.path.join(app, "Contents/Resources/icon.icns")
background = os.path.join(defines["here"], "background.png")  # noqa: F821
icon_locations = {"IngUn Antivirus.app": (300, 160)}
window_rect = ((200, 200), (600, 480))
default_view = "icon-view"
show_status_bar = show_tab_view = show_toolbar = show_pathbar = show_sidebar = False
icon_size = 128
text_size = 13
format = "ULFO"
