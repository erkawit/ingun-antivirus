package com.ingun.antivirus;

import android.app.Dialog;
import android.content.Intent;
import android.content.res.ColorStateList;
import android.graphics.Typeface;
import android.graphics.drawable.ColorDrawable;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.provider.Settings;
import android.view.Gravity;
import android.view.View;
import android.view.Window;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.ScrollView;
import android.widget.TextView;
import java.io.IOException;
import java.util.Locale;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * The window about a new version, which works like that of IngUn Explorer: what it brings, its download, and the question
 * whether to install it. The download goes on when the window or the page is closed.
 */
final class Offer extends Dialog {
    // Only the main thread uses these, apart from the wish to stop.
    static int percent = -1;
    private static long got;
    private static int problem;
    private static volatile boolean stop;
    /** Hears of every change. True when the download has just ended. */
    static java.util.function.Consumer<Boolean> listener;

    private final MainActivity activity;
    private final Ui ui;
    private final JSONObject release;
    private final LinearLayout box;
    private ProgressBar bar;
    private TextView far;

    Offer(MainActivity activity, JSONObject release) {
        super(activity);
        this.activity = activity;
        this.release = release;
        ui = new Ui(activity);
        requestWindowFeature(Window.FEATURE_NO_TITLE);
        setTitle(activity.getString(R.string.new_version, release.optString("version")));
        box = ui.column();
        GradientDrawable shape = ui.rounded(ui.color(R.color.card), 24);
        box.setBackground(shape);
        box.setPadding(ui.dp(22), ui.dp(24), ui.dp(22), ui.dp(16));
        FrameLayout around = new FrameLayout(activity);
        around.addView(box, Ui.cover());
        setContentView(around);
        Window window = getWindow();
        if (window != null) {
            window.setBackgroundDrawable(new ColorDrawable(0));
            int width = Math.min(activity.getResources().getDisplayMetrics().widthPixels - ui.dp(32), ui.dp(460));
            window.setLayout(width, Ui.WRAP);
        }
        Store.of(activity).edit().putString("seen", release.optString("version")).apply();
        draw();
    }

    private static String size(long bytes) {
        return String.format(Locale.ROOT, "%.1f MB", bytes / 1048576f);
    }

    private void add(View view, int above) {
        LinearLayout.LayoutParams params = Ui.wide(Ui.WRAP);
        params.topMargin = ui.dp(above);
        box.addView(view, params);
    }

    private TextView middle(TextView view) {
        view.setGravity(Gravity.CENTER);
        return view;
    }

    void draw() {
        boolean busy = percent >= 0;
        // Only the numbers change, so that reading the notes is not disturbed.
        if (busy && bar != null) {
            bar.setProgress(percent);
            far.setText(progress());
            return;
        }
        bar = null;
        boolean ready = Updates.isLoaded(activity, release);
        String version = release.optString("version");
        box.removeAllViews();
        ImageView sign = new ImageView(activity);
        sign.setImageResource(ready ? R.drawable.ic_check : R.drawable.ic_load);
        sign.setImageTintList(ColorStateList.valueOf(0xffffffff));
        sign.setPadding(ui.dp(14), ui.dp(14), ui.dp(14), ui.dp(14));
        GradientDrawable back = new GradientDrawable(GradientDrawable.Orientation.TL_BR, ready ? new int[] {0xff22b573, 0xff0b7a49} : new int[] {0xffff4b47, 0xffb3062f});
        back.setCornerRadius(ui.dp(18));
        sign.setBackground(back);
        LinearLayout.LayoutParams place = new LinearLayout.LayoutParams(ui.dp(58), ui.dp(58));
        place.gravity = Gravity.CENTER_HORIZONTAL;
        box.addView(sign, place);
        add(middle(activity.bold(activity.getString(busy ? R.string.o_loading : ready ? R.string.o_ready : R.string.o_found, version), 20, R.color.ink)), 12);
        add(middle(ui.text(activity.getString(R.string.o_yours, BuildConfig.VERSION_NAME), 13.5f, R.color.dim)), 2);
        if (Updates.isUrgent(release)) add(middle(activity.bold(activity.getString(R.string.urgent), 14, R.color.bad)), 6);

        add(activity.bold(activity.getString(R.string.o_new), 14.5f, R.color.ink), 14);
        LinearLayout notes = ui.column();
        notes.setPadding(ui.dp(14), ui.dp(12), ui.dp(14), ui.dp(12));
        JSONArray parts = Updates.notes(activity, release);
        for (int i = 0; i < parts.length(); i++) {
            JSONObject part = parts.optJSONObject(i);
            JSONArray items = part == null ? null : part.optJSONArray("items");
            if (part != null) notes.addView(activity.bold(part.optString("title"), 14, R.color.ink));
            for (int j = 0; items != null && j < items.length(); j++) {
                LinearLayout line = new LinearLayout(activity);
                line.setPadding(0, ui.dp(4), 0, 0);
                line.addView(ui.text("•  ", 14, R.color.dim));
                line.addView(ui.text(items.optString(j), 14, R.color.ink), Ui.fill());
                notes.addView(line);
            }
        }
        ScrollView scroll = new ScrollView(activity);
        GradientDrawable paper = ui.rounded(ui.color(R.color.page), 14);
        paper.setStroke(ui.dp(1), ui.color(R.color.line));
        scroll.setBackground(paper);
        scroll.addView(notes);
        LinearLayout.LayoutParams rest = new LinearLayout.LayoutParams(Ui.MATCH, Ui.WRAP, 1);
        rest.topMargin = ui.dp(7);
        box.addView(scroll, rest);

        if (busy) {
            bar = new ProgressBar(activity, null, android.R.attr.progressBarStyleHorizontal);
            bar.setProgressTintList(ColorStateList.valueOf(ui.color(R.color.accent)));
            bar.setProgress(percent);
            add(bar, 12);
            far = activity.bold(progress(), 15, R.color.accent);
            add(far, 2);
        } else if (problem != 0) {
            add(ui.text(activity.getString(problem), 14, R.color.bad), 12);
        } else if (ready) {
            add(activity.bold(activity.getString(R.string.o_ask), 14.5f, R.color.ink), 12);
            add(ui.text(activity.getString(R.string.o_ask_note), 13, R.color.dim), 2);
        }

        TextView strong = activity.button(busy ? R.string.o_hide : ready ? R.string.o_install : R.string.o_retry, !busy, busy ? this::dismiss : ready ? this::install : this::load);
        if (!busy && !ready && problem == 0) strong.setText(activity.getString(R.string.o_update, size(Updates.size(release))));
        add(strong, 16);
        TextView quiet = middle(ui.text(activity.getString(busy ? R.string.o_cancel : R.string.o_later), 15, R.color.accent));
        quiet.setTypeface(Typeface.DEFAULT_BOLD);
        quiet.setMinHeight(ui.dp(48));
        quiet.setBackground(ui.ripple(null));
        quiet.setOnClickListener(v -> {
            if (percent >= 0) stop = true;
            else dismiss();
        });
        add(quiet, 4);
    }

    private String progress() {
        return percent + "%  ·  " + size(got) + " / " + size(Updates.size(release));
    }

    private void load() {
        if (percent >= 0) return;
        percent = 0;
        got = 0;
        problem = 0;
        stop = false;
        tell(false);
        Handler main = new Handler(Looper.getMainLooper());
        android.content.Context app = activity.getApplicationContext();
        long all = Updates.size(release);
        new Thread(() -> {
            int failed = 0;
            try {
                Updates.load(app, release, bytes -> {
                    main.post(() -> {
                        if (percent < 0) return;
                        got = bytes;
                        percent = (int) (bytes * 100 / all);
                        tell(false);
                    });
                    return !stop;
                });
            } catch (Updates.Damaged e) {
                failed = R.string.o_damaged;
            } catch (IOException | RuntimeException e) {
                android.util.Log.w("IngUn", "could not load the update", e);
                failed = stop ? 0 : R.string.o_failed;
            }
            int why = failed;
            main.post(() -> {
                percent = -1;
                problem = why;
                tell(!stop);
            });
        }).start();
    }

    private static void tell(boolean ended) {
        if (listener != null) listener.accept(ended);
    }

    private void install() {
        if (!activity.getPackageManager().canRequestPackageInstalls()) {
            activity.open(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + activity.getPackageName())));
            return;
        }
        dismiss();
        android.content.Context app = activity.getApplicationContext();
        new Thread(() -> {
            try {
                Updates.install(app, release);
            } catch (IOException | RuntimeException e) {
                android.util.Log.w("IngUn", "could not update", e);
                new Handler(Looper.getMainLooper()).post(() -> android.widget.Toast.makeText(app, R.string.update_failed, android.widget.Toast.LENGTH_LONG).show());
            }
        }).start();
    }
}
