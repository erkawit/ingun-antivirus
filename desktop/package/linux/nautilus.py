"""The entry in the menu of files and folders in GNOME Files. It works where python3-nautilus is installed."""
import locale
import subprocess

from gi.repository import GObject, Nautilus


class ScanWithIngUn(GObject.GObject, Nautilus.MenuProvider):
    def get_file_items(self, *arguments):
        # Older versions give the window first.
        paths = [f.get_location().get_path() for f in arguments[-1]]
        paths = [p for p in paths if p]
        if not paths:
            return []
        thai = (locale.getlocale()[0] or "").startswith("th")
        item = Nautilus.MenuItem(name="IngUn::Scan", label="สแกนเลยด้วย IngUn Antivirus" if thai else "Scan now with IngUn Antivirus", icon="com.ingun.antivirus")
        item.connect("activate", lambda _: subprocess.Popen(["ingun-antivirus", *paths]))
        return [item]
