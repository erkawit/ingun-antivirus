package com.ingun.antivirus;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.os.SystemClock;
import android.text.format.DateUtils;
import java.io.File;

/** Hears of a memory card or a USB drive that was plugged in. */
public final class Plugged extends BroadcastReceiver {
    @Override
    public void onReceive(Context context, Intent intent) {
        if (!Intent.ACTION_MEDIA_MOUNTED.equals(intent.getAction()) || intent.getData() == null || intent.getData().getPath() == null) return;
        // A card that stays in the phone is reported after every start.
        if (SystemClock.elapsedRealtime() < 3 * DateUtils.MINUTE_IN_MILLIS) return;
        Drives.Drive drive = Drives.at(context, new File(intent.getData().getPath()));
        if (drive == null || !drive.visitor) return;
        String wish = Store.of(context).getString("drives", "scan");
        if (wish.equals("off")) return;
        if (wish.equals("scan") && Drives.allowed(context)) Work.visit(context, drive);
        else Work.tell(context, drive.folder.hashCode(), context.getString(R.string.plugged, drive.name), context.getString(R.string.plugged_note), "scan");
    }
}
