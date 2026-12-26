package com.ingun.antivirus;

import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.res.ColorStateList;
import android.database.Cursor;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.provider.Settings;
import android.text.format.DateUtils;
import android.view.Gravity;
import android.view.View;
import android.view.WindowInsets;
import android.view.inputmethod.EditorInfo;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.ScrollView;
import android.widget.Switch;
import android.widget.TextView;
import android.widget.Toast;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.List;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** The window: five pages with the tabs below, and what belongs to the last of them. */
public final class MainActivity extends Activity {
    private static final int PICK = 1;
    private static final List<String> PAGES = List.of("home", "scan", "holes", "news", "more");
    private static final int[] NAMES = {R.string.home, R.string.drives, R.string.holes, R.string.news, R.string.more};
    private static final int[] ICONS = {R.drawable.ic_home, R.drawable.ic_scan, R.drawable.ic_holes, R.drawable.ic_news, R.drawable.ic_more};
    /** These open from the last page, and going back leads to it. */
    private static final List<String> BELOW = List.of("history", "quarantine", "update", "settings");

    private Ui ui;
    private LinearLayout content;
    private LinearLayout tabs;
    private ScrollView scroll;
    private String page = "home";
    private boolean scanning;
    private boolean busy;
    Offer offer;
    private final java.util.function.Consumer<Boolean> heard = this::changed;
    /** About the last file or site: the text and its color. */
    private String said;
    private int saidColor;
    /** How far the scan of files is. Null when none is shown. */
    private TextView far;
    private TextView where;
    private Object back;
    private final android.os.Handler clock = new android.os.Handler(android.os.Looper.getMainLooper());
    private final Runnable tick = this::follow;

    @Override
    protected void attachBaseContext(android.content.Context base) {
        super.attachBaseContext(base);
        Ui.applyTheme(this, base);
    }

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        ui = new Ui(this);
        LinearLayout root = ui.column();
        root.setBackgroundColor(ui.color(R.color.bar));
        LinearLayout head = ui.row();
        head.setPadding(ui.dp(18), ui.dp(12), ui.dp(18), ui.dp(12));
        ImageView logo = new ImageView(this);
        logo.setImageResource(R.drawable.logo);
        head.addView(logo, new LinearLayout.LayoutParams(ui.dp(34), ui.dp(34)));
        TextView title = ui.text(getString(R.string.app_name), 19, R.color.on_bar);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        title.setPadding(ui.dp(12), 0, 0, 0);
        head.addView(title);
        root.addView(head);
        scroll = new ScrollView(this);
        scroll.setBackgroundColor(ui.color(R.color.page));
        content = ui.column();
        content.setPadding(ui.dp(16), ui.dp(16), ui.dp(16), ui.dp(24));
        scroll.addView(content);
        root.addView(scroll, Ui.rest());
        tabs = ui.row();
        tabs.setBackgroundColor(ui.color(R.color.card));
        root.addView(tabs);
        root.setOnApplyWindowInsetsListener((view, insets) -> {
            if (Build.VERSION.SDK_INT >= 30) {
                android.graphics.Insets bars = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
                root.setPadding(bars.left, bars.top, bars.right, 0);
                tabs.setPadding(0, 0, 0, bars.bottom);
                return WindowInsets.CONSUMED;
            }
            return view.onApplyWindowInsets(insets);
        });
        if (Build.VERSION.SDK_INT < 30) root.setFitsSystemWindows(true);
        setContentView(root);
        Work.plan(this);
        if (saved != null) page = saved.getString("page", page);
        else take(getIntent());
        draw();
        Offer.listener = heard;
        // Whoever came for something else is not asked about a new version.
        if (saved == null) greet(getIntent().hasExtra("page") || Intent.ACTION_SEND.equals(getIntent().getAction()));
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        take(intent);
        draw();
    }

    @Override
    protected void onSaveInstanceState(Bundle state) {
        state.putString("page", page);
        super.onSaveInstanceState(state);
    }

    @Override
    protected void onResume() {
        super.onResume();
        // An app may have been removed or a setting changed meanwhile.
        Work.await(this);
        draw();
    }

    @Override
    protected void onPause() {
        clock.removeCallbacks(tick);
        super.onPause();
    }

    private void go(String to) {
        page = to;
        said = null;
        draw();
        scroll.scrollTo(0, 0);
    }

    /** Takes over the gesture to go back only where there is a page to go back to. */
    private void watchBack() {
        if (Build.VERSION.SDK_INT < 33) return;
        boolean wanted = BELOW.contains(page);
        if (wanted && back == null) {
            android.window.OnBackInvokedCallback call = () -> go("more");
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT, call);
            back = call;
        } else if (!wanted && back != null) {
            getOnBackInvokedDispatcher().unregisterOnBackInvokedCallback((android.window.OnBackInvokedCallback) back);
            back = null;
        }
    }

    /** Before Android 13. Later ones use what watchBack() asks for. */
    @Override
    @android.annotation.SuppressLint("GestureBackNavigation")
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        if (BELOW.contains(page)) go("more");
        else super.onBackPressed();
    }

    @Override
    public void onRequestPermissionsResult(int request, String[] names, int[] answers) {
        super.onRequestPermissionsResult(request, names, answers);
        Work.await(this);
        draw();
    }

    @SuppressWarnings("deprecation")
    private void take(Intent intent) {
        String wanted = intent.getStringExtra("page");
        if (wanted != null && (PAGES.contains(wanted) || BELOW.contains(wanted))) page = wanted;
        if (!Intent.ACTION_SEND.equals(intent.getAction())) return;
        page = "home";
        Uri file = intent.getParcelableExtra(Intent.EXTRA_STREAM);
        String text = intent.getStringExtra(Intent.EXTRA_TEXT);
        if (file != null) checkFile(file);
        else if (text != null) checkSite(text);
    }

    // ---- Drawing ----

    private void draw() {
        content.removeAllViews();
        far = where = null;
        watchBack();
        switch (page) {
            case "scan" -> drawScan();
            case "more" -> drawMore();
            case "history" -> drawHistory();
            case "quarantine" -> drawQuarantine();
            case "settings" -> drawSettings();
            case "holes" -> drawHoles();
            case "news" -> drawNews();
            case "update" -> drawUpdate();
            default -> drawHome();
        }
        clock.removeCallbacks(tick);
        if (Scan.isRunning()) clock.postDelayed(tick, 500);
        tabs.removeAllViews();
        for (int i = 0; i < PAGES.size(); i++) {
            String to = PAGES.get(i);
            boolean here = to.equals(page) || to.equals("more") && BELOW.contains(page);
            LinearLayout tab = ui.column();
            tab.setGravity(Gravity.CENTER);
            tab.setMinimumHeight(ui.dp(58));
            tab.setBackground(ui.ripple(null));
            ImageView icon = new ImageView(this);
            icon.setImageResource(ICONS[i]);
            icon.setImageTintList(ColorStateList.valueOf(ui.color(here ? R.color.accent : R.color.dim)));
            tab.addView(icon, new LinearLayout.LayoutParams(ui.dp(24), ui.dp(24)));
            TextView name = ui.line(getString(NAMES[i]), 12, here ? R.color.ink : R.color.dim);
            name.setGravity(Gravity.CENTER);
            if (here) name.setTypeface(Typeface.DEFAULT_BOLD);
            tab.addView(name);
            tab.setSelected(here);
            tab.setOnClickListener(v -> go(to));
            tabs.addView(tab, Ui.fill());
        }
    }

    private LinearLayout card() {
        LinearLayout card = ui.column();
        GradientDrawable shape = ui.rounded(ui.color(R.color.card), 16);
        shape.setStroke(ui.dp(1), ui.color(R.color.line));
        card.setBackground(shape);
        card.setPadding(ui.dp(18), ui.dp(16), ui.dp(18), ui.dp(16));
        LinearLayout.LayoutParams params = Ui.wide(Ui.WRAP);
        params.bottomMargin = ui.dp(12);
        content.addView(card, params);
        return card;
    }

    TextView bold(CharSequence text, float size, int color) {
        TextView view = ui.text(text, size, color);
        view.setTypeface(Typeface.DEFAULT_BOLD);
        return view;
    }

    private void heading(int text) {
        TextView view = bold(getString(text), 16, R.color.ink);
        view.setPadding(ui.dp(4), ui.dp(12), 0, ui.dp(8));
        content.addView(view);
    }

    TextView button(int text, boolean strong, Runnable run) {
        TextView view = bold(getString(text), 15, strong ? R.color.on_bar : R.color.ink);
        GradientDrawable shape = ui.rounded(ui.color(strong ? R.color.accent : R.color.page), 12);
        if (!strong) shape.setStroke(ui.dp(1), ui.color(R.color.line));
        view.setBackground(ui.ripple(shape));
        view.setGravity(Gravity.CENTER);
        view.setMinHeight(ui.dp(48));
        view.setPadding(ui.dp(16), 0, ui.dp(16), 0);
        view.setOnClickListener(v -> run.run());
        view.setAccessibilityDelegate(new View.AccessibilityDelegate() {
            @Override
            public void onInitializeAccessibilityNodeInfo(View host, android.view.accessibility.AccessibilityNodeInfo info) {
                super.onInitializeAccessibilityNodeInfo(host, info);
                info.setClassName("android.widget.Button");
            }
        });
        return view;
    }

    private void add(LinearLayout card, View view, int above) {
        LinearLayout.LayoutParams params = Ui.wide(Ui.WRAP);
        params.topMargin = ui.dp(above);
        card.addView(view, params);
    }

    // ---- Overview ----

    private void drawHome() {
        SharedPreferences store = Store.of(this);
        List<Scanner.Finding> found = Store.found(this);
        int files = Store.foundFiles(this).size();
        int all = found.size() + files;
        long time = store.getLong("scanned", 0);
        JSONObject release = Updates.known(this);
        if (release != null) drawRelease(release);

        LinearLayout hero = card();
        hero.setGravity(Gravity.CENTER_HORIZONTAL);
        ImageView logo = new ImageView(this);
        logo.setImageResource(R.drawable.logo);
        hero.addView(logo, new LinearLayout.LayoutParams(ui.dp(116), ui.dp(116)));
        String title = scanning ? getString(R.string.scanning) : all > 0 ? getString(R.string.found, all) : getString(time == 0 ? R.string.never : R.string.safe);
        TextView big = bold(title, 22, scanning ? R.color.ink : all > 0 ? R.color.bad : time == 0 ? R.color.ink : R.color.good);
        big.setGravity(Gravity.CENTER);
        add(hero, big, 10);
        TextView note = ui.text(!found.isEmpty() ? getString(R.string.found_note) : files > 0 ? getString(R.string.file_threats, files) : time == 0 ? getString(R.string.never_note) : getString(R.string.safe_note, store.getInt("count", 0)) + "\n" + ago(time), 14, R.color.dim);
        note.setGravity(Gravity.CENTER);
        add(hero, note, 4);
        TextView scan = button(scanning ? R.string.scanning : R.string.scan_apps, true, this::scan);
        scan.setEnabled(!scanning);
        add(hero, scan, 16);
        TextView more = button(R.string.to_files, false, () -> go("scan"));
        if (files > 0) more.setText(getString(R.string.file_threats, files));
        add(hero, more, 8);
        drawSaid(hero);

        for (Scanner.Finding f : found) drawFinding(f);

        LinearLayout site = card();
        site.addView(bold(getString(R.string.site_title), 16, R.color.ink));
        site.addView(ui.text(getString(R.string.site_note), 13.5f, R.color.dim));
        EditText address = new EditText(this);
        address.setHint("https://");
        address.setContentDescription(getString(R.string.site_title));
        address.setSingleLine();
        address.setInputType(android.text.InputType.TYPE_CLASS_TEXT | android.text.InputType.TYPE_TEXT_VARIATION_URI);
        address.setImeOptions(EditorInfo.IME_ACTION_GO);
        address.setOnEditorActionListener((v, action, event) -> {
            checkSite(address.getText().toString());
            return true;
        });
        add(site, address, 6);
        add(site, button(R.string.check, false, () -> checkSite(address.getText().toString())), 8);
    }

    /** What came of the last file or site. */
    private void drawSaid(LinearLayout card) {
        if (said == null && !busy) return;
        TextView answer = bold(said == null ? getString(R.string.scanning) : said, 15, said == null ? R.color.dim : saidColor);
        answer.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        add(card, answer, 14);
    }

    private void drawFinding(Scanner.Finding f) {
        LinearLayout card = card();
        card.addView(bold(f.title, 17, R.color.ink));
        card.addView(bold(getString(f.isThreat() ? R.string.threat : R.string.suspicious) + " · " + f.shortName(), 14, f.isThreat() ? R.color.bad : R.color.warn));
        int why = f.name.startsWith("spyware/") ? R.string.spyware_note : f.isThreat() ? R.string.malware_note : R.string.control_note;
        add(card, ui.text(getString(why), 14, R.color.dim), 4);
        add(card, button(R.string.uninstall, true, () -> open(new Intent(Intent.ACTION_DELETE, Uri.parse("package:" + f.id)))), 12);
        LinearLayout more = ui.row();
        more.addView(button(R.string.app_info, false, () -> open(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:" + f.id)))), Ui.fill());
        View space = new View(this);
        more.addView(space, new LinearLayout.LayoutParams(ui.dp(8), 1));
        more.addView(button(R.string.trust, false, () -> {
            Store.trust(this, f.id);
            draw();
        }), Ui.fill());
        add(card, more, 8);
    }

    private void scan() {
        if (scanning) return;
        if (Build.VERSION.SDK_INT >= 33) requestPermissions(new String[] {"android.permission.POST_NOTIFICATIONS"}, 0);
        scanning = true;
        said = null;
        draw();
        new Thread(() -> {
            try {
                long started = System.currentTimeMillis();
                Scanner scanner = new Scanner(this);
                List<Scanner.Finding> before = Store.found(this);
                List<Scanner.Finding> found = scanner.apps(0, Store.trusted(this), () -> false);
                for (Scanner.Finding f : found) if (before.stream().noneMatch(b -> b.id.equals(f.id))) Store.note(this, "found", f.shortName(), f.title);
                Store.noteScan(this, "apps", "", scanner.count, found.size(), false);
                Store.save(this, found, scanner.count);
                Store.of(this).edit().putLong("looked", started).apply();
            } catch (IOException e) {
                android.util.Log.w("IngUn", "could not scan", e);
            }
            runOnUiThread(() -> {
                scanning = false;
                if (!isDestroyed()) draw();
            });
        }).start();
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request == PICK && result == RESULT_OK && data != null && data.getData() != null) checkFile(data.getData());
    }

    private void checkFile(Uri uri) {
        busy = true;
        said = null;
        new Thread(() -> {
            String text;
            int color = R.color.warn;
            try (InputStream in = getContentResolver().openInputStream(uri)) {
                if (in == null) throw new IOException("nothing there");
                String name = new Scanner(this).stream(in);
                text = name == null ? getString(R.string.file_clean, name(uri)) : getString(R.string.file_bad, name(uri), name.substring(name.indexOf('/') + 1));
                color = name == null ? R.color.good : R.color.bad;
            } catch (IOException | RuntimeException e) {
                android.util.Log.w("IngUn", "could not check the file", e);
                text = getString(R.string.file_error);
            }
            String answer = text;
            int shade = color;
            runOnUiThread(() -> {
                busy = false;
                say(answer, shade);
            });
        }).start();
        draw();
    }

    private String name(Uri uri) {
        try (Cursor cursor = getContentResolver().query(uri, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst() && cursor.getString(0) != null) return cursor.getString(0);
        } catch (RuntimeException e) {
            android.util.Log.w("IngUn", "no name", e);
        }
        return uri.getLastPathSegment() == null ? "" : uri.getLastPathSegment();
    }

    private void checkSite(String text) {
        String host = Defs.host(text);
        if (host.isEmpty()) {
            say(getString(R.string.site_wrong), R.color.warn);
            return;
        }
        try {
            Defs.unpack(this);
            boolean bad = Defs.isBadSite(Defs.read(this, "sites.bin"), host);
            say(getString(bad ? R.string.site_bad : R.string.site_fine, host), bad ? R.color.bad : R.color.good);
        } catch (IOException e) {
            say(getString(R.string.file_error), R.color.warn);
        }
    }

    private void say(String text, int color) {
        if (isDestroyed()) return;
        said = text;
        saidColor = color;
        draw();
        scroll.scrollTo(0, 0);
    }

    // ---- Files and drives ----

    private String size(long bytes) {
        return android.text.format.Formatter.formatShortFileSize(this, bytes);
    }

    /** Keeps the numbers of a running scan moving. */
    private void follow() {
        if (!Scan.isRunning() || page.equals("scan") && far == null) {
            draw();
            return;
        }
        if (far != null) {
            far.setText(getString(R.string.scan_count, Scan.files, Scan.found));
            where.setText(Scan.current.substring(Scan.current.lastIndexOf('/') + 1));
        }
        clock.postDelayed(tick, 500);
    }

    private void drawScan() {
        if (Scan.isRunning()) {
            LinearLayout card = card();
            card.addView(bold(getString(R.string.scanning_place, Scan.place), 18, R.color.ink));
            ProgressBar bar = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
            bar.setIndeterminate(true);
            bar.setIndeterminateTintList(ColorStateList.valueOf(ui.color(R.color.accent)));
            add(card, bar, 8);
            far = ui.text(getString(R.string.scan_count, Scan.files, Scan.found), 14, R.color.ink);
            add(card, far, 4);
            where = ui.line("", 13, R.color.dim);
            add(card, where, 2);
            add(card, button(R.string.stop, false, () -> Scan.stop = true), 12);
        }

        List<Scanner.Finding> found = Store.foundFiles(this);
        if (found.size() > 1) {
            LinearLayout card = card();
            card.addView(bold(getString(R.string.file_threats, found.size()), 18, R.color.bad));
            if (found.stream().anyMatch(Scanner.Finding::isThreat)) add(card, button(R.string.quarantine_all, true, () -> take(found.stream().filter(Scanner.Finding::isThreat).collect(java.util.stream.Collectors.toList()))), 12);
        }
        for (Scanner.Finding f : found) drawFile(f);

        if (!Drives.allowed(this)) {
            LinearLayout card = card();
            card.addView(bold(getString(R.string.files_allow), 17, R.color.ink));
            add(card, ui.text(getString(R.string.files_allow_note), 14, R.color.dim), 4);
            add(card, button(R.string.allow, true, this::askForFiles), 14);
        } else {
            for (Drives.Drive drive : Drives.all(this)) drawDrive(drive);
            TextView hint = ui.text(getString(R.string.usb_hint), 13, R.color.dim);
            hint.setPadding(ui.dp(4), 0, ui.dp(4), ui.dp(12));
            content.addView(hint);
        }

        LinearLayout one = card();
        one.addView(bold(getString(R.string.one_file), 16, R.color.ink));
        one.addView(ui.text(getString(R.string.one_file_note), 13.5f, R.color.dim));
        TextView file = button(busy ? R.string.scanning : R.string.scan_file, false, () -> startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"), PICK));
        file.setEnabled(!busy);
        add(one, file, 12);
        drawSaid(one);
    }

    private void askForFiles() {
        if (Build.VERSION.SDK_INT >= 30) open(Drives.ask(this));
        else requestPermissions(new String[] {android.Manifest.permission.READ_EXTERNAL_STORAGE, android.Manifest.permission.WRITE_EXTERNAL_STORAGE}, 0);
    }

    private void drawDrive(Drives.Drive drive) {
        LinearLayout card = card();
        LinearLayout row = ui.row();
        ImageView icon = new ImageView(this);
        icon.setImageResource(R.drawable.ic_drive);
        icon.setImageTintList(ColorStateList.valueOf(ui.color(R.color.accent)));
        row.addView(icon, new LinearLayout.LayoutParams(ui.dp(28), ui.dp(28)));
        LinearLayout text = ui.column();
        text.setPadding(ui.dp(14), 0, 0, 0);
        text.addView(bold(drive.name, 17, R.color.ink));
        long total = drive.folder.getTotalSpace();
        text.addView(ui.text(getString(R.string.free_of, size(drive.folder.getUsableSpace()), size(total)), 13.5f, R.color.dim));
        row.addView(text, Ui.fill());
        card.addView(row);
        ProgressBar used = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
        used.setMax(1000);
        used.setProgress(total == 0 ? 0 : (int) (1000 * (total - drive.folder.getUsableSpace()) / total));
        used.setProgressTintList(ColorStateList.valueOf(ui.color(R.color.accent)));
        used.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        add(card, used, 6);
        JSONObject visit = Drives.visit(this, drive);
        add(card, ui.text(visit == null ? getString(R.string.visited_never) : getString(R.string.visited, ago(visit.optLong("time")), visit.optInt("files")), 13, R.color.dim), 2);
        TextView go = button(R.string.scan_now, true, () -> {
            if (Build.VERSION.SDK_INT >= 33) requestPermissions(new String[] {"android.permission.POST_NOTIFICATIONS"}, 0);
            ScanService.start(this, drive.folder);
            // It needs a moment to begin.
            clock.removeCallbacks(tick);
            clock.postDelayed(tick, 400);
            scroll.smoothScrollTo(0, 0);
        });
        go.setEnabled(!Scan.isRunning());
        go.setAlpha(Scan.isRunning() ? 0.5f : 1);
        add(card, go, 12);
    }

    private void drawFile(Scanner.Finding f) {
        LinearLayout card = card();
        card.addView(bold(f.title, 16, R.color.ink));
        card.addView(bold(getString(f.isThreat() ? R.string.threat : R.string.suspicious) + " · " + f.shortName(), 14, f.isThreat() ? R.color.bad : R.color.warn));
        add(card, ui.text(f.id, 12.5f, R.color.dim), 4);
        add(card, ui.text(getString(R.string.file_note), 13.5f, R.color.dim), 4);
        LinearLayout more = ui.row();
        more.addView(button(R.string.quarantine_it, true, () -> take(List.of(f))), Ui.fill());
        more.addView(new View(this), new LinearLayout.LayoutParams(ui.dp(8), 1));
        more.addView(button(R.string.trust_file, false, () -> {
            Store.trustFile(this, new java.io.File(f.id));
            draw();
        }), Ui.fill());
        add(card, more, 12);
    }

    private void take(List<Scanner.Finding> findings) {
        away(() -> {
            boolean failed = false;
            for (Scanner.Finding f : findings) {
                try {
                    Quarantine.take(this, f);
                } catch (IOException e) {
                    android.util.Log.w("IngUn", "it stays where it is", e);
                    failed = true;
                }
            }
            return failed ? R.string.quarantine_failed : 0;
        });
    }

    // ---- More ----

    private void entry(int icon, String title, String note, Runnable run) {
        LinearLayout card = card();
        LinearLayout row = ui.row();
        if (icon != 0) {
            ImageView view = new ImageView(this);
            view.setImageResource(icon);
            view.setImageTintList(ColorStateList.valueOf(ui.color(R.color.accent)));
            row.addView(view, new LinearLayout.LayoutParams(ui.dp(26), ui.dp(26)));
        }
        LinearLayout text = ui.column();
        text.setPadding(icon == 0 ? 0 : ui.dp(14), 0, 0, 0);
        text.addView(bold(title, 16, R.color.ink));
        if (!note.isEmpty()) text.addView(ui.text(note, 13.5f, R.color.dim));
        row.addView(text, Ui.fill());
        card.addView(row);
        if (run == null) return;
        card.setBackground(ui.ripple((GradientDrawable) card.getBackground()));
        card.setOnClickListener(v -> run.run());
    }

    private void drawMore() {
        int kept = Quarantine.list(this).size();
        entry(R.drawable.ic_history, getString(R.string.history), getString(R.string.history_note), () -> go("history"));
        entry(R.drawable.ic_lock, getString(R.string.quarantine), kept == 0 ? getString(R.string.quarantine_none) : getString(R.string.quarantine_note, kept), () -> go("quarantine"));
        entry(R.drawable.ic_update, getString(R.string.update), getString(R.string.update_note), () -> go("update"));
        entry(R.drawable.ic_settings, getString(R.string.settings), getString(R.string.settings_note), () -> go("settings"));
        content.addView(ui.text(getString(R.string.app_version, BuildConfig.VERSION_NAME) + "\n" + getString(R.string.about), 13, R.color.dim));
    }

    private void drawHistory() {
        heading(R.string.history);
        JSONArray all = Store.history(this);
        if (all.length() == 0) {
            entry(0, getString(R.string.history_none), "", null);
            return;
        }
        for (int i = all.length() - 1; i >= Math.max(0, all.length() - 100); i--) drawEvent(all.optJSONObject(i));
        content.addView(button(R.string.history_clear, false, () -> {
            Store.of(this).edit().remove("history").apply();
            draw();
        }), Ui.wide(Ui.WRAP));
    }

    private void drawEvent(JSONObject event) {
        String text = event.optString("text");
        String path = event.optString("path");
        String title;
        switch (event.optString("what")) {
            case "scan" -> {
                title = switch (text) {
                    case "apps" -> getString(R.string.h_apps);
                    case "downloads" -> getString(R.string.h_downloads);
                    case "plan" -> getString(R.string.h_plan, path);
                    default -> getString(R.string.h_drive, path);
                };
                path = getString(R.string.h_result, event.optInt("files"), event.optInt("found")) + (event.optBoolean("stopped") ? " · " + getString(R.string.h_stopped) : "");
            }
            case "found" -> title = getString(R.string.h_found, text);
            case "quarantined" -> title = getString(R.string.h_quarantined, text);
            case "restored" -> title = getString(R.string.h_restored, text);
            case "deleted" -> title = getString(R.string.h_deleted, text);
            case "definitions" -> title = getString(R.string.h_definitions);
            default -> title = getString(R.string.h_app, text);
        }
        boolean bad = event.optString("what").equals("found") || event.optInt("found") > 0;
        CharSequence time = DateUtils.formatDateTime(this, event.optLong("time"), DateUtils.FORMAT_SHOW_DATE | DateUtils.FORMAT_SHOW_TIME | DateUtils.FORMAT_ABBREV_MONTH);
        entry(bad ? R.drawable.ic_warn : R.drawable.ic_check, title, (path.isEmpty() ? "" : path + "\n") + time, null);
    }

    private void drawQuarantine() {
        heading(R.string.quarantine);
        List<Quarantine.Item> all = Quarantine.list(this);
        if (all.isEmpty()) entry(R.drawable.ic_check, getString(R.string.quarantine_none), "", null);
        for (Quarantine.Item item : all) {
            LinearLayout card = card();
            card.addView(bold(new java.io.File(item.path).getName(), 16, R.color.ink));
            card.addView(bold(item.name.substring(item.name.indexOf('/') + 1), 14, R.color.bad));
            add(card, ui.text(item.path + "\n" + ago(item.time), 12.5f, R.color.dim), 4);
            LinearLayout both = ui.row();
            both.addView(button(R.string.delete, true, () -> sure(R.string.delete_ask, R.string.delete, () -> away(() -> {
                Quarantine.erase(this, item);
                return 0;
            }))), Ui.fill());
            both.addView(new View(this), new LinearLayout.LayoutParams(ui.dp(8), 1));
            both.addView(button(R.string.restore, false, () -> sure(R.string.restore_ask, R.string.restore, () -> away(() -> {
                Quarantine.restore(this, item);
                return R.string.restored;
            }, R.string.file_error))), Ui.fill());
            add(card, both, 12);
        }
    }

    private void sure(int question, int yes, Runnable run) {
        new android.app.AlertDialog.Builder(this).setMessage(question).setPositiveButton(yes, (d, w) -> run.run()).setNegativeButton(R.string.o_cancel, null).show();
    }

    // ---- Settings ----

    private void flip(int title, int note, String key, boolean usual, Runnable then) {
        LinearLayout card = card();
        LinearLayout row = ui.row();
        LinearLayout text = ui.column();
        text.addView(bold(getString(title), 16, R.color.ink));
        text.addView(ui.text(getString(note), 14, R.color.dim));
        row.addView(text, Ui.fill());
        Switch flip = new Switch(this);
        flip.setChecked(Store.of(this).getBoolean(key, usual));
        flip.setContentDescription(getString(title));
        flip.setMinimumHeight(ui.dp(48));
        flip.setOnCheckedChangeListener((v, on) -> {
            Store.of(this).edit().putBoolean(key, on).apply();
            then.run();
        });
        row.addView(flip);
        card.addView(row);
    }

    private void choice(int title, String key, String usual, String[] values, int[] names, Runnable then) {
        int now = Math.max(0, List.of(values).indexOf(Store.of(this).getString(key, usual)));
        CharSequence[] texts = new CharSequence[names.length];
        for (int i = 0; i < names.length; i++) texts[i] = getString(names[i]);
        entry(0, getString(title), texts[now].toString(), () -> new android.app.AlertDialog.Builder(this).setTitle(title).setSingleChoiceItems(texts, now, (d, which) -> {
            Store.of(this).edit().putString(key, values[which]).apply();
            d.dismiss();
            then.run();
        }).setNegativeButton(R.string.o_cancel, null).show());
    }

    private void drawSettings() {
        heading(R.string.s_protection);
        if (!Drives.allowed(this)) entry(R.drawable.ic_warn, getString(R.string.files_allow), getString(R.string.files_allow_note), this::askForFiles);
        choice(R.string.s_drives, "drives", "scan", new String[] {"scan", "ask", "off"}, new int[] {R.string.drives_scan, R.string.drives_ask, R.string.drives_off}, this::draw);
        flip(R.string.s_downloads, R.string.s_downloads_note, "downloads", true, () -> Work.await(this));
        flip(R.string.s_auto, R.string.s_auto_note, "auto", true, () -> { });
        choice(R.string.s_plan, "plan", "week", new String[] {"day", "week", "off"}, new int[] {R.string.plan_day, R.string.plan_week, R.string.plan_off}, this::draw);
        flip(R.string.browser, R.string.browser_note, "browser", true, () -> { });
        heading(R.string.s_app);
        flip(R.string.s_quiet, R.string.s_quiet_note, "quiet", false, () -> { });
        choice(R.string.s_theme, "theme", "system", new String[] {"system", "light", "dark"}, new int[] {R.string.theme_system, R.string.theme_light, R.string.theme_dark}, this::recreate);
        heading(R.string.s_trusted);
        drawTrusted("trusted", 1);
        drawTrusted("trustedFiles", 2);
        if (Store.trusted(this).isEmpty() && Store.trustedFiles(this).isEmpty()) entry(0, getString(R.string.s_trusted_none), "", null);
    }

    /** Behind each name stand numbers that say which version of it is meant. */
    private void drawTrusted(String key, int numbers) {
        for (String each : new java.util.TreeSet<>(Store.of(this).getStringSet(key, java.util.Set.of()))) {
            String name = each;
            for (int i = 0; i < numbers; i++) name = name.substring(0, name.lastIndexOf(' '));
            LinearLayout card = card();
            card.addView(ui.text(name, 14, R.color.ink));
            add(card, button(R.string.remove, false, () -> {
                java.util.Set<String> left = new java.util.HashSet<>(Store.of(this).getStringSet(key, java.util.Set.of()));
                left.remove(each);
                Store.of(this).edit().putStringSet(key, left).apply();
                draw();
            }), 8);
        }
    }

    // ---- Holes ----

    private void drawHoles() {
        heading(R.string.system);
        for (Health.Check check : Health.system(this)) drawCheck(check);
        heading(R.string.programs);
        List<Health.Check> apps = Health.apps(this);
        for (Health.Check check : apps) drawCheck(check);
        if (apps.isEmpty()) drawCheck(new Health.Check(Health.GOOD, getString(R.string.no_programs), "", ""));
        heading(R.string.recent);
        JSONArray holes = list("holes.json");
        for (int i = 0; i < Math.min(40, holes.length()); i++) {
            JSONArray hole = holes.optJSONArray(i);
            link(hole.optString(3), hole.optString(0) + " · " + hole.optString(4), "https://nvd.nist.gov/vuln/detail/" + hole.optString(0));
        }
    }

    private void drawCheck(Health.Check check) {
        LinearLayout card = card();
        LinearLayout row = ui.row();
        ImageView sign = new ImageView(this);
        sign.setImageResource(check.state == Health.GOOD ? R.drawable.ic_check : R.drawable.ic_warn);
        sign.setImageTintList(ColorStateList.valueOf(ui.color(check.state == Health.GOOD ? R.color.good : check.state == Health.WARN ? R.color.warn : R.color.bad)));
        row.addView(sign, new LinearLayout.LayoutParams(ui.dp(24), ui.dp(24)));
        LinearLayout text = ui.column();
        text.setPadding(ui.dp(14), 0, 0, 0);
        text.addView(bold(check.title, 15, R.color.ink));
        if (!check.note.isEmpty()) text.addView(ui.text(check.note, 13.5f, R.color.dim));
        row.addView(text, Ui.fill());
        card.addView(row);
        if (check.state == Health.GOOD || check.fix.isEmpty()) return;
        add(card, button(R.string.open, false, () -> open(check.fix.startsWith("https:") ? new Intent(Intent.ACTION_VIEW, Uri.parse(check.fix)) : new Intent(check.fix))), 12);
    }

    // ---- News ----

    private JSONArray list(String name) {
        try {
            Defs.unpack(this);
            return new JSONArray(new String(Defs.read(this, name), StandardCharsets.UTF_8));
        } catch (IOException | JSONException e) {
            android.util.Log.w("IngUn", "no " + name, e);
            return new JSONArray();
        }
    }

    private void link(String title, String note, String url) {
        LinearLayout card = card();
        card.setBackground(ui.ripple((GradientDrawable) card.getBackground()));
        card.addView(bold(title, 15, R.color.ink));
        add(card, ui.text(note, 13, R.color.dim), 3);
        card.setOnClickListener(v -> {
            if (url.startsWith("https://")) open(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
        });
    }

    private void drawNews() {
        JSONArray news = list("news.json");
        for (int i = 0; i < news.length(); i++) {
            JSONObject item = news.optJSONObject(i);
            link(item.optString("title"), item.optString("source") + " · " + ago(item.optLong("time") * 1000), item.optString("url"));
        }
        if (news.length() == 0) card().addView(ui.text(getString(R.string.no_news), 15, R.color.dim));
    }

    // ---- Updates ----

    private void drawRelease(JSONObject release) {
        LinearLayout card = card();
        GradientDrawable shape = new GradientDrawable(GradientDrawable.Orientation.TL_BR, new int[] {0xffd8233f, 0xff8d0f33, 0xff0b1033});
        shape.setCornerRadius(ui.dp(16));
        card.setBackground(shape);
        card.addView(bold(getString(R.string.new_version, release.optString("version")), 19, R.color.on_bar));
        if (Updates.isUrgent(release)) card.addView(ui.text(getString(R.string.urgent), 14, R.color.on_bar));
        JSONArray parts = Updates.notes(this, release);
        StringBuilder text = new StringBuilder();
        for (int i = 0; i < parts.length(); i++) {
            JSONObject part = parts.optJSONObject(i);
            JSONArray items = part == null ? null : part.optJSONArray("items");
            for (int j = 0; items != null && j < items.length(); j++) text.append("• ").append(items.optString(j)).append('\n');
        }
        if (text.length() > 0) add(card, ui.text(text.toString().trim(), 14, R.color.on_bar), 8);
        TextView go = button(Updates.isLoaded(this, release) ? R.string.o_install : R.string.install, false, () -> offer(release));
        if (Offer.percent >= 0) go.setText(getString(R.string.loading, Offer.percent));
        add(card, go, 14);
    }

    private void offer(JSONObject release) {
        if (offer != null && offer.isShowing()) return;
        offer = new Offer(this, release);
        offer.show();
    }

    /** The download went on, or it has ended. */
    private void changed(boolean ended) {
        if (offer != null && offer.isShowing()) offer.draw();
        if (page.equals("home") || page.equals("update")) draw();
        JSONObject release = Updates.known(this);
        // Done in the background, it asks by itself.
        if (ended && release != null) offer(release);
    }

    /** Says that the app was updated, and looks for something even newer. */
    private void greet(boolean quiet) {
        SharedPreferences store = Store.of(this);
        String before = store.getString("version", "");
        if (!before.equals(BuildConfig.VERSION_NAME)) {
            store.edit().putString("version", BuildConfig.VERSION_NAME).apply();
            if (!before.isEmpty()) Store.note(this, "app", BuildConfig.VERSION_NAME, "");
            if (!before.isEmpty()) Toast.makeText(this, getString(R.string.o_arrived, BuildConfig.VERSION_NAME), Toast.LENGTH_LONG).show();
        }
        new Thread(() -> {
            Updates.tidy(this);
            if (System.currentTimeMillis() - store.getLong("asked", 0) > DateUtils.HOUR_IN_MILLIS) {
                try {
                    Updates.look(this);
                    store.edit().putLong("asked", System.currentTimeMillis()).apply();
                } catch (IOException e) {
                    android.util.Log.w("IngUn", "no answer about new versions", e);
                }
            }
            runOnUiThread(() -> {
                JSONObject release = Updates.known(this);
                if (isDestroyed() || isFinishing() || release == null) return;
                draw();
                // By itself the window opens once for each version, and again while a loaded one waits.
                boolean unseen = !release.optString("version").equals(store.getString("seen", ""));
                if (!quiet && Offer.percent < 0 && (unseen || Updates.isLoaded(this, release))) offer(release);
            });
        }).start();
    }

    @Override
    protected void onDestroy() {
        if (offer != null) offer.dismiss();
        if (Offer.listener == heard) Offer.listener = null;
        super.onDestroy();
    }

    private void drawUpdate() {
        JSONObject release = Updates.known(this);
        if (release != null) drawRelease(release);
        LinearLayout app = card();
        app.addView(bold(getString(R.string.app_version, BuildConfig.VERSION_NAME), 16, R.color.ink));
        add(app, button(busy ? R.string.scanning : R.string.check_updates, false, () -> away(() -> {
            JSONObject found = Updates.look(this);
            if (found != null) runOnUiThread(() -> offer(found));
            return found == null ? R.string.up_to_date : 0;
        })), 12);

        LinearLayout defs = card();
        JSONObject about = Defs.about(this);
        JSONObject counts = about.optJSONObject("counts");
        if (counts == null) counts = new JSONObject();
        defs.addView(bold(getString(R.string.definitions), 16, R.color.ink));
        defs.addView(ui.text(getString(R.string.definitions_note, ago(about.optLong("time") * 1000), counts.optInt("sha256") + counts.optInt("sha1") + counts.optInt("md5"), counts.optInt("sites"), counts.optInt("holes")), 14, R.color.dim));
        add(defs, button(busy ? R.string.scanning : R.string.update_definitions, false, () -> away(() -> Defs.update(this) ? R.string.new_definitions : R.string.up_to_date)), 12);
    }

    private interface Task {
        int run() throws IOException;
    }

    /** Runs something that needs the network and says how it went. */
    private void away(Task task) {
        away(task, R.string.no_connection);
    }

    private void away(Task task, int trouble) {
        if (busy) return;
        busy = true;
        draw();
        new Thread(() -> {
            int text;
            try {
                text = task.run();
            } catch (IOException | RuntimeException e) {
                android.util.Log.w("IngUn", "it did not work", e);
                text = trouble;
            }
            int answer = text;
            runOnUiThread(() -> {
                busy = false;
                if (isDestroyed()) return;
                draw();
                if (answer != 0) toast(answer);
            });
        }).start();
    }

    // ---- Small things ----

    private void toast(int text) {
        Toast.makeText(this, text, Toast.LENGTH_LONG).show();
    }

    private static CharSequence ago(long time) {
        return DateUtils.getRelativeTimeSpanString(time, System.currentTimeMillis(), DateUtils.MINUTE_IN_MILLIS);
    }

    void open(Intent intent) {
        try {
            startActivity(intent);
        } catch (android.content.ActivityNotFoundException | SecurityException e) {
            open(new Intent(Settings.ACTION_SETTINGS));
        }
    }
}
