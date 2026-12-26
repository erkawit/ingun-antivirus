# How the disk image looks. Used by dmgbuild.
app = defines["app"]  # noqa: F821
files = [app]
symlinks = {"Applications": "/Applications"}
icon_locations = {"IngUn Antivirus.app": (150, 170), "Applications": (410, 170)}
window_rect = ((200, 200), (560, 360))
icon_size = 112
format = "ULFO"
