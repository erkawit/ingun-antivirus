package com.ingun.antivirus;

import android.app.Activity;
import android.content.Context;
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
    private static final List<String> BELOW = List.of("deep", "history", "quarantine", "update", "settings");

    private Ui ui;
    private LinearLayout content;
    private LinearLayout tabs;
    private LinearLayout head;
    /** Where the next card goes. */
    private LinearLayout into;
    private boolean visible;
    private ScrollView scroll;
    private String page = "home";
    private boolean scanning;
    private boolean busy;
    private boolean deeper;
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
        head = ui.row();
        head.setMinimumHeight(ui.dp(60));
        root.addView(head);
        scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        scroll.setVerticalScrollBarEnabled(false);
        // Below the head, the page looks like a sheet with round corners.
        scroll.setOutlineProvider(new android.view.ViewOutlineProvider() {
            @Override
            public void getOutline(View view, android.graphics.Outline outline) {
                int round = page.equals("home") ? 0 : ui.dp(24);
                outline.setRoundRect(0, 0, view.getWidth(), view.getHeight() + round, round);
            }
        });
        scroll.setClipToOutline(true);
        scroll.setBackgroundColor(ui.color(R.color.page));
        content = ui.column();
        scroll.addView(content);
        root.addView(scroll, Ui.rest());
        tabs = ui.row();
        tabs.setBackgroundColor(ui.color(R.color.card));
        root.addView(tabs);
        root.setOnApplyWindowInsetsListener((view, insets) -> {
            if (Build.VERSION.SDK_INT >= 30) {
                android.graphics.Insets bars = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
                root.setPadding(bars.left, bars.top, bars.right, 0);
                tabs.setPadding(ui.dp(6), 0, ui.dp(6), bars.bottom);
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
        visible = true;
        Work.await(this);
        draw();
    }

    @Override
    protected void onPause() {
        visible = false;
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
        into = content;
        far = where = null;
        watchBack();
        boolean home = page.equals("home");
        int side = home ? 0 : ui.dp(16);
        content.setPadding(side, home ? 0 : ui.dp(18), side, ui.dp(24));
        scroll.invalidateOutline();
        drawHead();
        switch (page) {
            case "scan" -> drawScan();
            case "more" -> drawMore();
            case "deep" -> drawDeep();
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
        drawTabs();
    }

    private void drawHead() {
        head.removeAllViews();
        boolean below = BELOW.contains(page);
        head.setPadding(ui.dp(below ? 6 : 20), 0, ui.dp(16), 0);
        if (below) {
            android.widget.ImageButton view = ui.button(R.drawable.ic_back, R.string.back, v -> go("more"));
            view.setImageTintList(ColorStateList.valueOf(ui.color(R.color.on_bar)));
            head.addView(view);
        } else if (page.equals("home")) {
            ImageView logo = new ImageView(this);
            logo.setImageResource(R.drawable.logo);
            logo.setPadding(0, 0, ui.dp(10), 0);
            head.addView(logo, new LinearLayout.LayoutParams(ui.dp(42), ui.dp(32)));
        }
        TextView title = bold(getString(switch (page) {
            case "scan" -> R.string.to_files;
            case "holes" -> R.string.holes;
            case "news" -> R.string.news;
            case "more" -> R.string.more;
            case "deep" -> R.string.deep;
            case "history" -> R.string.history;
            case "quarantine" -> R.string.quarantine;
            case "update" -> R.string.update;
            case "settings" -> R.string.settings;
            default -> R.string.app_name;
        }), page.equals("home") ? 18 : 22, R.color.on_bar);
        if (Build.VERSION.SDK_INT >= 28) title.setAccessibilityHeading(true);
        title.setPadding(ui.dp(below ? 4 : 0), 0, 0, 0);
        head.addView(title, Ui.fill());
    }

    private void drawTabs() {
        tabs.removeAllViews();
        for (int i = 0; i < PAGES.size(); i++) {
            String to = PAGES.get(i);
            boolean here = to.equals(page) || to.equals("more") && BELOW.contains(page);
            LinearLayout tab = ui.column();
            tab.setGravity(Gravity.CENTER);
            tab.setMinimumHeight(ui.dp(66));
            ImageView icon = new ImageView(this);
            icon.setImageResource(ICONS[i]);
            icon.setImageTintList(ColorStateList.valueOf(ui.color(here ? R.color.accent : R.color.dim)));
            icon.setPadding(ui.dp(16), ui.dp(4), ui.dp(16), ui.dp(4));
            if (here) icon.setBackground(ui.rounded(tint(R.color.accent), 16));
            tab.addView(icon, new LinearLayout.LayoutParams(ui.dp(56), ui.dp(32)));
            TextView name = ui.line(getString(NAMES[i]), 12, here ? R.color.ink : R.color.dim);
            name.setGravity(Gravity.CENTER);
            name.setPadding(0, ui.dp(3), 0, 0);
            if (here) name.setTypeface(Typeface.DEFAULT_BOLD);
            tab.addView(name);
            tab.setSelected(here);
            tab.setOnClickListener(v -> go(to));
            tabs.addView(tab, Ui.fill());
        }
    }

    /** A light shade of a color, to put behind something in that color. */
    private int tint(int color) {
        return ui.color(color) & 0xffffff | 0x1f000000;
    }

    /** A white box with something in it. */
    private LinearLayout card() {
        LinearLayout card = ui.column();
        card.setBackground(ui.rounded(ui.color(R.color.card), 20));
        card.setPadding(ui.dp(18), ui.dp(18), ui.dp(18), ui.dp(18));
        LinearLayout.LayoutParams params = Ui.wide(Ui.WRAP);
        params.bottomMargin = ui.dp(12);
        into.addView(card, params);
        return card;
    }

    /** A white box for lines, which row() puts into it. */
    private LinearLayout group() {
        LinearLayout group = card();
        group.setPadding(0, ui.dp(4), 0, ui.dp(4));
        group.setClipToOutline(true);
        return group;
    }

    private ImageView chip(int icon, int color, int size) {
        ImageView view = new ImageView(this);
        view.setImageResource(icon);
        view.setImageTintList(ColorStateList.valueOf(ui.color(color)));
        view.setBackground(ui.rounded(tint(color), size * 0.32f));
        int space = ui.dp(size * 0.24f);
        view.setPadding(space, space, space, space);
        view.setLayoutParams(new LinearLayout.LayoutParams(ui.dp(size), ui.dp(size)));
        return view;
    }

    /** One line of a group: a sign, a title with a note, and something at the end. Without an end, one that can be tapped shows an arrow. */
    private LinearLayout row(LinearLayout group, View sign, CharSequence title, CharSequence note, View end, Runnable run) {
        int left = sign == null ? 18 : 18 + sign.getLayoutParams().width * 160 / getResources().getDisplayMetrics().densityDpi + 14;
        if (group.getChildCount() > 0) {
            View line = new View(this);
            line.setBackgroundColor(ui.color(R.color.line));
            LinearLayout.LayoutParams params = Ui.wide(Math.max(1, ui.dp(0.7f)));
            params.setMarginStart(ui.dp(left));
            group.addView(line, params);
        }
        LinearLayout row = ui.row();
        row.setPadding(ui.dp(18), ui.dp(13), ui.dp(18), ui.dp(13));
        row.setMinimumHeight(ui.dp(62));
        if (sign != null) row.addView(sign);
        LinearLayout text = ui.column();
        text.setPadding(sign == null ? 0 : ui.dp(14), 0, ui.dp(8), 0);
        text.addView(bold(title, 15.5f, R.color.ink));
        if (note.length() > 0) text.addView(ui.text(note, 13.5f, R.color.dim));
        row.addView(text, Ui.fill());
        if (end != null) {
            row.addView(end);
        } else if (run != null) {
            ImageView arrow = new ImageView(this);
            arrow.setImageResource(R.drawable.ic_next);
            arrow.setImageTintList(ColorStateList.valueOf(ui.color(R.color.dim)));
            row.addView(arrow, new LinearLayout.LayoutParams(ui.dp(20), ui.dp(20)));
        }
        if (run != null) {
            row.setBackground(ui.ripple(null));
            row.setOnClickListener(v -> run.run());
        }
        group.addView(row);
        return text;
    }

    /** What a page shows when there is nothing. */
    private void empty(int icon, int color, int text) {
        LinearLayout box = ui.column();
        box.setGravity(Gravity.CENTER_HORIZONTAL);
        box.setPadding(ui.dp(24), ui.dp(72), ui.dp(24), ui.dp(24));
        box.addView(chip(icon, color, 84));
        TextView view = ui.text(getString(text), 16, R.color.dim);
        view.setGravity(Gravity.CENTER);
        view.setPadding(0, ui.dp(18), 0, 0);
        box.addView(view);
        into.addView(box);
    }

    TextView bold(CharSequence text, float size, int color) {
        TextView view = ui.text(text, size, color);
        view.setTypeface(Typeface.DEFAULT_BOLD);
        return view;
    }

    private void heading(CharSequence text) {
        TextView view = bold(text, 14.5f, R.color.dim);
        if (Build.VERSION.SDK_INT >= 28) view.setAccessibilityHeading(true);
        view.setPadding(ui.dp(6), ui.dp(10), 0, ui.dp(8));
        into.addView(view);
    }

    private void heading(int text) {
        heading(getString(text));
    }

    TextView button(int text, boolean strong, Runnable run) {
        TextView view = bold(getString(text), 15, strong ? R.color.on_bar : R.color.accent);
        GradientDrawable shape = ui.rounded(strong ? ui.color(R.color.strong) : tint(R.color.accent), 25);
        view.setBackground(ui.ripple(shape));
        view.setGravity(Gravity.CENTER);
        view.setMinHeight(ui.dp(50));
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

    /** A button at the end of a line. */
    private TextView small(int text, boolean strong, Runnable run) {
        TextView view = button(text, strong, run);
        view.setTextSize(14);
        view.setMinHeight(ui.dp(42));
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
        boolean running = scanning || Scan.isRunning();
        drawHero(running, all, files, time);

        LinearLayout rest = ui.column();
        rest.setPadding(ui.dp(16), ui.dp(16), ui.dp(16), 0);
        content.addView(rest);
        into = rest;
        JSONObject release = Updates.known(this);
        if (release != null) drawRelease(release);
        for (Scanner.Finding f : found) drawFinding(f);
        if (!Drives.allowed(this)) row(group(), chip(R.drawable.ic_drive, R.color.warn, 42), getString(R.string.files_allow), getString(R.string.files_allow_short), null, this::askForFiles);

        int holes = 0;
        for (Health.Check check : Health.system(this)) if (check.state != Health.GOOD) holes++;
        for (Health.Check check : Health.apps(this)) if (check.state != Health.GOOD) holes++;
        int kept = Quarantine.list(this).size();
        // Nothing yet, right after the installation.
        long known = Defs.about(this).optLong("time");
        LinearLayout first = ui.row();
        first.setPadding(0, 0, 0, ui.dp(12));
        tile(first, R.drawable.ic_drive, files > 0 ? R.color.bad : R.color.info, R.string.to_files, files > 0 ? getString(R.string.found, files) : getString(R.string.tile_files), "scan");
        tile(first, R.drawable.ic_holes, holes > 0 ? R.color.warn : R.color.good, R.string.tile_holes, holes > 0 ? getString(R.string.tile_look, holes) : getString(R.string.tile_fine), "holes");
        rest.addView(first);
        LinearLayout second = ui.row();
        second.setPadding(0, 0, 0, ui.dp(12));
        tile(second, R.drawable.ic_lock, R.color.info, R.string.quarantine, kept > 0 ? getString(R.string.tile_kept, kept) : getString(R.string.tile_none), "quarantine");
        tile(second, R.drawable.ic_update, R.color.good, R.string.definitions, known == 0 ? getString(R.string.tile_fine) : ago(known * 1000), "update");
        rest.addView(second);

        LinearLayout site = card();
        site.addView(bold(getString(R.string.site_title), 16, R.color.ink));
        site.addView(ui.text(getString(R.string.site_note), 13.5f, R.color.dim));
        LinearLayout line = ui.row();
        line.setBackground(ui.rounded(ui.color(R.color.page), 26));
        line.setPadding(ui.dp(18), ui.dp(5), ui.dp(5), ui.dp(5));
        EditText address = new EditText(this);
        address.setHint("https://");
        address.setBackground(null);
        address.setPadding(0, 0, ui.dp(8), 0);
        address.setMinHeight(ui.dp(42));
        address.setTextSize(15.5f);
        address.setContentDescription(getString(R.string.site_title));
        address.setSingleLine();
        address.setInputType(android.text.InputType.TYPE_CLASS_TEXT | android.text.InputType.TYPE_TEXT_VARIATION_URI);
        address.setImeOptions(EditorInfo.IME_ACTION_GO);
        address.setOnEditorActionListener((v, action, event) -> {
            checkSite(address.getText().toString());
            return true;
        });
        line.addView(address, Ui.fill());
        line.addView(small(R.string.check, true, () -> checkSite(address.getText().toString())));
        add(site, line, 12);

        heading(R.string.guarding);
        LinearLayout guards = group();
        boolean allowed = Drives.allowed(this);
        guard(guards, R.drawable.ic_check, R.string.guard_apps, true, true);
        guard(guards, R.drawable.ic_load, R.string.guard_downloads, store.getBoolean("downloads", true), allowed);
        guard(guards, R.drawable.ic_drive, R.string.guard_drives, !store.getString("drives", "scan").equals("off"), allowed);
        guard(guards, R.drawable.ic_holes, R.string.guard_sites, store.getBoolean("browser", true), true);
    }

    /** How the phone is, in one look, and the button that checks all of it. */
    private void drawHero(boolean running, int all, int files, long time) {
        LinearLayout hero = ui.column();
        hero.setGravity(Gravity.CENTER_HORIZONTAL);
        hero.setPadding(ui.dp(24), ui.dp(10), ui.dp(24), ui.dp(28));
        int low = all > 0 && !running ? 0xff9b0f32 : 0xff27204f;
        GradientDrawable sky = new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM, new int[] {ui.color(R.color.bar), low});
        float round = ui.dp(30);
        sky.setCornerRadii(new float[] {0, 0, 0, 0, round, round, round, round});
        hero.setBackground(sky);
        int color = running ? 0xffff8d97 : all > 0 ? 0xffff6b78 : time == 0 ? 0xffffc168 : 0xff4fe59a;
        Ring ring = new Ring(this, color, running, ui.dp(5));
        ImageView logo = new ImageView(this);
        logo.setImageResource(R.drawable.logo);
        android.widget.FrameLayout.LayoutParams middle = new android.widget.FrameLayout.LayoutParams(ui.dp(92), ui.dp(92), Gravity.CENTER);
        ring.addView(logo, middle);
        hero.addView(ring, new LinearLayout.LayoutParams(ui.dp(164), ui.dp(164)));
        TextView big = bold(running ? getString(R.string.scanning) : all > 0 ? getString(R.string.found, all) : getString(time == 0 ? R.string.never : R.string.safe), 25, R.color.on_bar);
        big.setGravity(Gravity.CENTER);
        add(hero, big, 14);
        String text = scanning ? getString(R.string.scanning_apps) : running ? getString(R.string.scan_count, Scan.files, Scan.found) : all > files ? getString(R.string.found_note) : files > 0 ? getString(R.string.file_threats, files)
            : time == 0 ? getString(R.string.never_note) : getString(R.string.safe_line, store().getInt("count", 0), ago(time));
        TextView note = ui.text(text, 14.5f, R.color.on_bar);
        note.setAlpha(0.8f);
        note.setGravity(Gravity.CENTER);
        add(hero, note, 4);
        if (running && !scanning) far = note;
        boolean look = files > 0 && all == files && !running;
        TextView go = button(running ? R.string.stop : look ? R.string.look : R.string.scan_all, true, running ? () -> Scan.stop = true : look ? () -> go("scan") : this::scan);
        go.setBackground(ui.ripple(ui.rounded(running ? 0x33ffffff : 0xffffffff, 28)));
        if (!running) go.setTextColor(0xff9c0024);
        go.setTextSize(17);
        go.setMinHeight(ui.dp(56));
        go.setVisibility(scanning ? View.INVISIBLE : View.VISIBLE);
        add(hero, go, 20);
        if (said != null || busy) {
            LinearLayout box = ui.column();
            box.setBackground(ui.rounded(ui.color(R.color.card), 16));
            box.setPadding(ui.dp(16), 0, ui.dp(16), ui.dp(14));
            drawSaid(box);
            add(hero, box, 14);
        }
        content.addView(hero);
    }

    private SharedPreferences store() {
        return Store.of(this);
    }

    private void tile(LinearLayout row, int icon, int color, int title, CharSequence note, String to) {
        LinearLayout tile = ui.column();
        tile.setBackground(ui.ripple(ui.rounded(ui.color(R.color.card), 20)));
        tile.setPadding(ui.dp(16), ui.dp(16), ui.dp(12), ui.dp(14));
        tile.addView(chip(icon, color, 42));
        TextView name = bold(getString(title), 15, R.color.ink);
        name.setPadding(0, ui.dp(12), 0, ui.dp(1));
        tile.addView(name);
        tile.addView(ui.text(note, 13, color == R.color.info ? R.color.dim : color));
        tile.setOnClickListener(v -> go(to));
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(0, Ui.MATCH, 1);
        if (row.getChildCount() == 0) params.setMarginEnd(ui.dp(12));
        row.setBaselineAligned(false);
        row.addView(tile, params);
    }

    private void guard(LinearLayout group, int icon, int title, boolean on, boolean allowed) {
        int color = !on ? R.color.dim : allowed ? R.color.good : R.color.warn;
        TextView state = bold(getString(!on ? R.string.is_off : allowed ? R.string.is_on : R.string.is_waiting), 13, color);
        state.setBackground(ui.rounded(tint(color), 14));
        state.setPadding(ui.dp(11), ui.dp(4), ui.dp(11), ui.dp(4));
        row(group, chip(icon, color, 36), getString(title), "", state, on && !allowed ? this::askForFiles : () -> go("settings"));
    }

    /** What came of the last file or site. */
    private void drawSaid(LinearLayout card) {
        if (said == null && !busy) return;
        TextView answer = bold(said == null ? getString(R.string.scanning) : said, 15, said == null ? R.color.dim : saidColor);
        answer.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        add(card, answer, 14);
    }

    /** The head of a card about something dangerous. */
    private LinearLayout danger(Scanner.Finding f) {
        LinearLayout card = card();
        LinearLayout row = ui.row();
        int color = f.isThreat() ? R.color.bad : R.color.warn;
        row.addView(chip(R.drawable.ic_warn, color, 46));
        LinearLayout text = ui.column();
        text.setPadding(ui.dp(14), 0, 0, 0);
        text.addView(bold(f.title, 16.5f, R.color.ink));
        text.addView(bold(getString(f.isThreat() ? R.string.threat : R.string.suspicious) + " · " + f.shortName(), 13.5f, color));
        row.addView(text, Ui.fill());
        card.addView(row);
        return card;
    }

    /** Two buttons next to each other. */
    private void pair(LinearLayout card, View left, View right, int above) {
        LinearLayout both = ui.row();
        both.addView(left, Ui.fill());
        both.addView(new View(this), new LinearLayout.LayoutParams(ui.dp(10), 1));
        both.addView(right, Ui.fill());
        add(card, both, above);
    }

    private void drawFinding(Scanner.Finding f) {
        LinearLayout card = danger(f);
        int why = f.name.startsWith("spyware/") ? R.string.spyware_note : f.isThreat() ? R.string.malware_note : f.name.startsWith("unsure/") ? R.string.unsure_note : R.string.control_note;
        add(card, ui.text(getString(why), 14, R.color.dim), 12);
        add(card, button(R.string.uninstall, true, () -> open(new Intent(Intent.ACTION_DELETE, Uri.parse("package:" + f.id)))), 14);
        pair(card, button(R.string.app_info, false, () -> open(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:" + f.id)))), button(R.string.trust, false, () -> {
            Store.trust(this, f.id);
            draw();
        }), 8);
    }

    /** Checks the apps, and then the files. */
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
                if (isDestroyed()) return;
                // The files come next, if the app may read them. Android only lets a visible app start this.
                if (visible && Drives.allowed(this) && !Scan.isRunning()) {
                    for (Drives.Drive drive : Drives.all(this)) if (!drive.visitor) begin(drive);
                }
                draw();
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
            Lookalike.Reason reason = bad ? null : new Lookalike(Defs.web(this)).name(host);
            if (reason != null && reason.isFake()) say(getString(R.string.site_like, host, reason.name, reason.what.replace(".*", ".com")), R.color.bad);
            else say(getString(bad ? R.string.site_bad : R.string.site_fine, host), bad ? R.color.bad : R.color.good);
        } catch (IOException | org.json.JSONException e) {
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
        if (!Scan.isRunning() || far == null && (page.equals("scan") || page.equals("home"))) {
            draw();
            return;
        }
        if (far != null) far.setText(getString(R.string.scan_count, Scan.files, Scan.found));
        if (where != null) where.setText(Scan.current.substring(Scan.current.lastIndexOf('/') + 1));
        clock.postDelayed(tick, 500);
    }

    private void begin(Drives.Drive drive) {
        ScanService.start(this, drive.folder);
        // It needs a moment to begin.
        clock.removeCallbacks(tick);
        clock.postDelayed(tick, 400);
    }

    private void drawScan() {
        if (Scan.isRunning()) {
            LinearLayout card = card();
            GradientDrawable sky = new GradientDrawable(GradientDrawable.Orientation.TL_BR, new int[] {0xff27204f, ui.color(R.color.bar)});
            sky.setCornerRadius(ui.dp(20));
            card.setBackground(sky);
            LinearLayout row = ui.row();
            Ring ring = new Ring(this, 0xffff8d97, true, ui.dp(3));
            ImageView logo = new ImageView(this);
            logo.setImageResource(R.drawable.logo);
            ring.addView(logo, new android.widget.FrameLayout.LayoutParams(ui.dp(36), ui.dp(36), Gravity.CENTER));
            row.addView(ring, new LinearLayout.LayoutParams(ui.dp(68), ui.dp(68)));
            LinearLayout text = ui.column();
            text.setPadding(ui.dp(14), 0, 0, 0);
            text.addView(bold(getString(R.string.scanning_place, Scan.place), 17, R.color.on_bar));
            far = ui.text(getString(R.string.scan_count, Scan.files, Scan.found), 14, R.color.on_bar);
            text.addView(far);
            where = ui.line("", 12.5f, R.color.on_bar);
            where.setAlpha(0.7f);
            text.addView(where);
            row.addView(text, Ui.fill());
            card.addView(row);
            TextView stop = button(R.string.stop, true, () -> Scan.stop = true);
            stop.setBackground(ui.ripple(ui.rounded(0x33ffffff, 25)));
            add(card, stop, 14);
        }

        List<Scanner.Finding> found = Store.foundFiles(this);
        if (found.stream().filter(Scanner.Finding::isThreat).count() > 1) {
            LinearLayout card = card();
            card.addView(bold(getString(R.string.file_threats, found.size()), 18, R.color.bad));
            add(card, button(R.string.quarantine_all, true, () -> take(found.stream().filter(Scanner.Finding::isThreat).collect(java.util.stream.Collectors.toList()))), 12);
            add(card, button(R.string.delete_all, false, () -> delete(found)), 8);
        }
        for (Scanner.Finding f : found) drawFile(f);

        if (!Drives.allowed(this)) {
            LinearLayout card = card();
            card.setGravity(Gravity.CENTER_HORIZONTAL);
            card.setPadding(ui.dp(22), ui.dp(26), ui.dp(22), ui.dp(20));
            card.addView(chip(R.drawable.ic_drive, R.color.info, 64));
            TextView title = bold(getString(R.string.files_allow), 18, R.color.ink);
            title.setGravity(Gravity.CENTER);
            add(card, title, 14);
            TextView note = ui.text(getString(R.string.files_allow_note), 14, R.color.dim);
            note.setGravity(Gravity.CENTER);
            add(card, note, 4);
            add(card, button(R.string.allow, true, this::askForFiles), 18);
        } else {
            LinearLayout group = group();
            for (Drives.Drive drive : Drives.all(this)) drawDrive(group, drive);
            TextView hint = ui.text(getString(R.string.usb_hint), 13, R.color.dim);
            hint.setPadding(ui.dp(6), 0, ui.dp(6), ui.dp(14));
            into.addView(hint);
        }

        LinearLayout one = group();
        TextView pick = small(busy ? R.string.scanning : R.string.pick, false, this::pick);
        pick.setEnabled(!busy);
        row(one, chip(R.drawable.ic_file, R.color.info, 44), getString(R.string.one_file), getString(R.string.one_file_note), pick, null);
        if (said != null || busy) {
            LinearLayout box = ui.column();
            box.setPadding(ui.dp(18), 0, ui.dp(18), ui.dp(14));
            drawSaid(box);
            one.addView(box);
        }
    }

    private void pick() {
        startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"), PICK);
    }

    private void askForFiles() {
        if (Build.VERSION.SDK_INT >= 30) open(Drives.ask(this));
        else requestPermissions(new String[] {android.Manifest.permission.READ_EXTERNAL_STORAGE, android.Manifest.permission.WRITE_EXTERNAL_STORAGE}, 0);
    }

    private void drawDrive(LinearLayout group, Drives.Drive drive) {
        long total = drive.folder.getTotalSpace();
        long free = drive.folder.getUsableSpace();
        TextView go = small(R.string.check, true, () -> {
            if (Build.VERSION.SDK_INT >= 33) requestPermissions(new String[] {"android.permission.POST_NOTIFICATIONS"}, 0);
            begin(drive);
            scroll.smoothScrollTo(0, 0);
        });
        go.setContentDescription(getString(R.string.check) + " " + drive.name);
        go.setEnabled(!Scan.isRunning());
        go.setAlpha(Scan.isRunning() ? 0.4f : 1);
        LinearLayout text = row(group, chip(drive.visitor ? R.drawable.ic_usb : R.drawable.ic_phone, drive.visitor ? R.color.accent : R.color.info, 44), drive.name, "", go, null);
        ProgressBar used = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
        used.setProgressDrawable(meter(R.color.info));
        used.setMax(1000);
        used.setProgress(total == 0 ? 0 : (int) (1000 * (total - free) / total));
        used.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        LinearLayout.LayoutParams params = Ui.wide(ui.dp(6));
        params.setMargins(0, ui.dp(7), ui.dp(6), ui.dp(6));
        text.addView(used, params);
        text.addView(ui.text(getString(R.string.free_of, size(free), size(total)), 13, R.color.dim));
        JSONObject visit = Drives.visit(this, drive);
        text.addView(ui.text(visit == null ? getString(R.string.visited_never) : getString(R.string.visited, ago(visit.optLong("time")), visit.optInt("files")), 13, R.color.dim));
    }

    private android.graphics.drawable.Drawable meter(int color) {
        android.graphics.drawable.LayerDrawable both = new android.graphics.drawable.LayerDrawable(new android.graphics.drawable.Drawable[] {ui.rounded(tint(color), 3),
            new android.graphics.drawable.ScaleDrawable(ui.rounded(ui.color(color), 3), Gravity.START, 1, -1)});
        both.setId(0, android.R.id.background);
        both.setId(1, android.R.id.progress);
        return both;
    }

    private void drawFile(Scanner.Finding f) {
        LinearLayout card = danger(f);
        add(card, ui.text(f.id, 12.5f, R.color.dim), 10);
        int note = !f.name.startsWith(Worms.NAME) ? R.string.file_note : f.name.endsWith("Autorun") ? R.string.worm_autorun : R.string.worm_note;
        add(card, ui.text(getString(note), 13.5f, R.color.dim), 4);
        pair(card, button(R.string.quarantine_it, true, () -> take(List.of(f))), button(R.string.delete_file, false, () -> delete(List.of(f))), 14);
        add(card, button(R.string.trust_file, false, () -> {
            Store.trustFile(this, new java.io.File(f.id));
            draw();
        }), 8);
    }

    private void delete(List<Scanner.Finding> findings) {
        String question = findings.size() == 1 ? getString(R.string.delete_ask) : getString(R.string.delete_all_ask, findings.size());
        sure(question, R.string.delete, () -> deal(findings, Quarantine::delete, R.string.delete_failed));
    }

    private void take(List<Scanner.Finding> findings) {
        deal(findings, Quarantine::take, R.string.quarantine_failed);
    }

    private interface Deal {
        void with(Context context, Scanner.Finding finding) throws IOException;
    }

    private void deal(List<Scanner.Finding> findings, Deal deal, int problem) {
        away(() -> {
            boolean failed = false;
            for (Scanner.Finding f : findings) {
                try {
                    deal.with(this, f);
                } catch (IOException e) {
                    android.util.Log.w("IngUn", "it stays where it is", e);
                    failed = true;
                }
            }
            return failed ? problem : 0;
        });
    }

    // ---- More ----

    private void drawMore() {
        int kept = Quarantine.list(this).size();
        LinearLayout group = group();
        row(group, chip(R.drawable.ic_deep, R.color.info, 44), getString(R.string.deep), getString(R.string.deep_note), null, () -> go("deep"));
        row(group, chip(R.drawable.ic_history, R.color.info, 44), getString(R.string.history), getString(R.string.history_note), null, () -> go("history"));
        row(group, chip(R.drawable.ic_lock, R.color.bad, 44), getString(R.string.quarantine), kept == 0 ? getString(R.string.quarantine_none) : getString(R.string.quarantine_note, kept), null, () -> go("quarantine"));
        row(group, chip(R.drawable.ic_update, R.color.good, 44), getString(R.string.update), getString(R.string.update_note), null, () -> go("update"));
        row(group, chip(R.drawable.ic_settings, R.color.warn, 44), getString(R.string.settings), getString(R.string.settings_note), null, () -> go("settings"));
        LinearLayout about = ui.column();
        about.setGravity(Gravity.CENTER_HORIZONTAL);
        about.setPadding(ui.dp(24), ui.dp(24), ui.dp(24), 0);
        ImageView logo = new ImageView(this);
        logo.setImageResource(R.drawable.logo);
        about.addView(logo, new LinearLayout.LayoutParams(ui.dp(64), ui.dp(64)));
        TextView name = bold("IngUn Antivirus " + BuildConfig.VERSION_NAME, 15, R.color.ink);
        name.setPadding(0, ui.dp(8), 0, ui.dp(2));
        name.setGravity(Gravity.CENTER);
        about.addView(name);
        TextView note = ui.text(getString(R.string.about), 13, R.color.dim);
        note.setGravity(Gravity.CENTER);
        about.addView(note);
        into.addView(about);
    }

    private void drawHistory() {
        JSONArray all = Store.history(this);
        if (all.length() == 0) {
            empty(R.drawable.ic_history, R.color.info, R.string.history_none);
            return;
        }
        String day = "";
        LinearLayout group = null;
        for (int i = all.length() - 1; i >= Math.max(0, all.length() - 100); i--) {
            JSONObject event = all.optJSONObject(i);
            String its = DateUtils.isToday(event.optLong("time")) ? getString(R.string.today) : DateUtils.formatDateTime(this, event.optLong("time"), DateUtils.FORMAT_SHOW_DATE);
            if (group == null || !its.equals(day)) {
                heading(its);
                group = group();
                day = its;
            }
            drawEvent(group, event);
        }
        into.addView(button(R.string.history_clear, false, () -> sure(R.string.history_ask, R.string.history_clear, () -> {
            Store.of(this).edit().remove("history").apply();
            draw();
        })), Ui.wide(Ui.WRAP));
    }

    private void drawEvent(LinearLayout group, JSONObject event) {
        String text = event.optString("text");
        String path = event.optString("path");
        String title;
        switch (event.optString("what")) {
            case "scan" -> {
                title = switch (text) {
                    case "apps" -> getString(R.string.h_apps);
                    case "deep" -> getString(R.string.deep);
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
        String what = event.optString("what");
        boolean bad = what.equals("found") || event.optInt("found") > 0;
        int icon = switch (what) {
            case "scan" -> bad ? R.drawable.ic_warn : R.drawable.ic_check;
            case "found" -> R.drawable.ic_warn;
            case "quarantined" -> R.drawable.ic_lock;
            case "definitions", "app" -> R.drawable.ic_update;
            default -> R.drawable.ic_file;
        };
        int color = bad ? R.color.bad : what.equals("scan") ? R.color.good : R.color.info;
        CharSequence time = DateUtils.formatDateTime(this, event.optLong("time"), DateUtils.FORMAT_SHOW_TIME);
        row(group, chip(icon, color, 40), title, path, ui.text(time, 12.5f, R.color.dim), null);
    }

    private void drawQuarantine() {
        List<Quarantine.Item> all = Quarantine.list(this);
        if (all.isEmpty()) empty(R.drawable.ic_lock, R.color.good, R.string.quarantine_none);
        for (Quarantine.Item item : all) {
            LinearLayout card = card();
            LinearLayout row = ui.row();
            row.addView(chip(R.drawable.ic_lock, R.color.bad, 46));
            LinearLayout text = ui.column();
            text.setPadding(ui.dp(14), 0, 0, 0);
            text.addView(bold(new java.io.File(item.path).getName(), 16.5f, R.color.ink));
            text.addView(bold(item.name.substring(item.name.indexOf('/') + 1) + " · " + ago(item.time), 13.5f, R.color.bad));
            row.addView(text, Ui.fill());
            card.addView(row);
            add(card, ui.text(item.path, 12.5f, R.color.dim), 10);
            pair(card, button(R.string.delete, true, () -> sure(R.string.delete_ask, R.string.delete, () -> away(() -> {
                Quarantine.erase(this, item);
                return 0;
            }))), button(R.string.restore, false, () -> sure(R.string.restore_ask, R.string.restore, () -> away(() -> {
                Quarantine.restore(this, item);
                return R.string.restored;
            }, R.string.file_error))), 14);
        }
    }

    private void sure(int question, int yes, Runnable run) {
        sure(getString(question), yes, run);
    }

    private void sure(String question, int yes, Runnable run) {
        new android.app.AlertDialog.Builder(this).setMessage(question).setPositiveButton(yes, (d, w) -> run.run()).setNegativeButton(R.string.o_cancel, null).show();
    }

    // ---- Settings ----

    private void flip(LinearLayout group, int title, int note, String key, boolean usual, Runnable then) {
        Switch flip = new Switch(this);
        flip.setChecked(Store.of(this).getBoolean(key, usual));
        flip.setContentDescription(getString(title));
        flip.setMinimumHeight(ui.dp(40));
        flip.setThumbTintList(null);
        flip.setTrackTintList(null);
        flip.setThumbTextPadding(0);
        flip.setSwitchMinWidth(ui.dp(48));
        flip.setTrackDrawable(track());
        flip.setThumbDrawable(thumb());
        flip.setOnCheckedChangeListener((v, on) -> {
            Store.of(this).edit().putBoolean(key, on).apply();
            then.run();
        });
        row(group, null, getString(title), getString(note), flip, flip::toggle);
    }

    private android.graphics.drawable.Drawable track() {
        android.graphics.drawable.StateListDrawable track = new android.graphics.drawable.StateListDrawable();
        for (boolean on : new boolean[] {true, false}) {
            GradientDrawable shape = ui.rounded(on ? 0xff12935a : 0xff8a8ca5, 14);
            shape.setSize(ui.dp(48), ui.dp(28));
            track.addState(on ? new int[] {android.R.attr.state_checked} : new int[0], shape);
        }
        return track;
    }

    private android.graphics.drawable.Drawable thumb() {
        GradientDrawable shape = ui.rounded(0xffffffff, 14);
        shape.setSize(ui.dp(28), ui.dp(28));
        // Keeps the circle away from the edge.
        shape.setStroke(ui.dp(6), 0);
        return shape;
    }

    private void choice(LinearLayout group, int title, String key, String usual, String[] values, int[] names, Runnable then) {
        int now = Math.max(0, List.of(values).indexOf(Store.of(this).getString(key, usual)));
        CharSequence[] texts = new CharSequence[names.length];
        for (int i = 0; i < names.length; i++) texts[i] = getString(names[i]);
        row(group, null, getString(title), texts[now], null, () -> new android.app.AlertDialog.Builder(this).setTitle(title).setSingleChoiceItems(texts, now, (d, which) -> {
            Store.of(this).edit().putString(key, values[which]).apply();
            d.dismiss();
            then.run();
        }).setNegativeButton(R.string.o_cancel, null).show());
    }

    private void drawSettings() {
        heading(R.string.s_protection);
        LinearLayout guard = group();
        if (!Drives.allowed(this)) row(guard, null, getString(R.string.files_allow), getString(R.string.files_allow_short), null, this::askForFiles);
        choice(guard, R.string.s_drives, "drives", "scan", new String[] {"scan", "ask", "off"}, new int[] {R.string.drives_scan, R.string.drives_ask, R.string.drives_off}, this::draw);
        choice(guard, R.string.s_plan, "plan", "week", new String[] {"day", "week", "off"}, new int[] {R.string.plan_day, R.string.plan_week, R.string.plan_off}, this::draw);
        flip(guard, R.string.s_downloads, R.string.s_downloads_note, "downloads", true, () -> Work.await(this));
        flip(guard, R.string.s_auto, R.string.s_auto_note, "auto", true, () -> { });
        flip(guard, R.string.browser, R.string.browser_note, "browser", true, () -> { });
        flip(guard, R.string.strict, R.string.strict_note, "strict", false, () -> { });
        heading(R.string.s_app);
        LinearLayout app = group();
        choice(app, R.string.s_theme, "theme", "system", new String[] {"system", "light", "dark"}, new int[] {R.string.theme_system, R.string.theme_light, R.string.theme_dark}, this::recreate);
        flip(app, R.string.s_quiet, R.string.s_quiet_note, "quiet", false, () -> { });
        heading(R.string.s_trusted);
        LinearLayout fine = group();
        drawTrusted(fine, "trusted", 1);
        drawTrusted(fine, "trustedFiles", 2);
        if (fine.getChildCount() == 0) row(fine, null, getString(R.string.s_trusted_none), "", null, null);
    }

    /** Behind each name stand numbers that say which version of it is meant. */
    private void drawTrusted(LinearLayout group, String key, int numbers) {
        for (String each : new java.util.TreeSet<>(Store.of(this).getStringSet(key, java.util.Set.of()))) {
            String name = each;
            for (int i = 0; i < numbers; i++) name = name.substring(0, name.lastIndexOf(' '));
            row(group, null, name, "", small(R.string.remove, false, () -> {
                java.util.Set<String> left = new java.util.HashSet<>(Store.of(this).getStringSet(key, java.util.Set.of()));
                left.remove(each);
                Store.of(this).edit().putStringSet(key, left).apply();
                draw();
            }), null);
        }
    }

    // ---- Holes ----

    private void drawHoles() {
        heading(R.string.system);
        LinearLayout system = group();
        for (Health.Check check : Health.system(this)) drawCheck(system, check);
        heading(R.string.programs);
        LinearLayout programs = group();
        List<Health.Check> apps = Health.apps(this);
        for (Health.Check check : apps) drawCheck(programs, check);
        if (apps.isEmpty()) drawCheck(programs, new Health.Check(Health.GOOD, getString(R.string.no_programs), "", ""));
        heading(R.string.recent);
        LinearLayout world = group();
        JSONArray holes = list("holes.json");
        for (int i = 0; i < Math.min(40, holes.length()); i++) {
            JSONArray hole = holes.optJSONArray(i);
            link(world, hole.optString(3), hole.optString(0) + " · " + hole.optString(4), "https://nvd.nist.gov/vuln/detail/" + hole.optString(0));
        }
    }

    private void drawCheck(LinearLayout group, Health.Check check) {
        boolean good = check.state == Health.GOOD;
        int color = good ? R.color.good : check.state == Health.UNKNOWN ? R.color.dim : check.state == Health.WARN ? R.color.warn : R.color.bad;
        Runnable fix = good || check.fix.isEmpty() ? null : () -> open(check.fix.startsWith("https:") ? new Intent(Intent.ACTION_VIEW, Uri.parse(check.fix))
            : check.fix.startsWith("package:") ? new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse(check.fix)) : new Intent(check.fix));
        row(group, chip(good ? R.drawable.ic_check : R.drawable.ic_warn, color, 40), check.title, check.note, null, fix);
    }

    // ---- Deep check ----

    /** Only tells. A line leads to the settings of Android at most, where the user decides. */
    private void drawDeep() {
        long time = Deep.time(this);
        List<List<Health.Check>> groups = Deep.last(this);
        long odd = groups.stream().flatMap(List::stream).filter(c -> c.state > Health.GOOD).count();
        LinearLayout card = card();
        LinearLayout row = ui.row();
        int color = deeper || time == 0 ? R.color.info : odd > 0 ? R.color.warn : R.color.good;
        row.addView(chip(deeper || time == 0 ? R.drawable.ic_deep : odd > 0 ? R.drawable.ic_warn : R.drawable.ic_check, color, 46));
        LinearLayout text = ui.column();
        text.setPadding(ui.dp(14), 0, 0, 0);
        text.addView(bold(deeper ? getString(R.string.scanning) : time == 0 ? getString(R.string.deep_never) : odd > 0 ? getString(R.string.found, (int) odd) : getString(R.string.deep_fine), 17, R.color.ink));
        text.addView(ui.text(time == 0 ? getString(R.string.deep_note) : ago(time), 13.5f, R.color.dim));
        row.addView(text, Ui.fill());
        card.addView(row);
        add(card, ui.text(getString(R.string.deep_promise), 14, R.color.dim), 12);
        TextView go = button(time == 0 ? R.string.deep_start : R.string.deep_again, true, this::lookDeeper);
        go.setEnabled(!deeper);
        go.setAlpha(deeper ? 0.4f : 1);
        add(card, go, 14);
        int[] names = {R.string.deep_system, R.string.deep_admins, R.string.deep_hidden};
        for (int i = 0; !deeper && i < Math.min(names.length, groups.size()); i++) {
            heading(names[i]);
            LinearLayout group = group();
            for (Health.Check check : groups.get(i)) drawCheck(group, check);
        }
        TextView limits = ui.text(getString(R.string.deep_limits), 13, R.color.dim);
        limits.setPadding(ui.dp(6), ui.dp(6), ui.dp(6), 0);
        into.addView(limits);
    }

    private void lookDeeper() {
        if (deeper) return;
        deeper = true;
        draw();
        new Thread(() -> {
            try {
                Deep.look(getApplicationContext());
            } catch (RuntimeException e) {
                android.util.Log.w("IngUn", "the deep check did not end", e);
            }
            runOnUiThread(() -> {
                deeper = false;
                if (!isDestroyed()) draw();
            });
        }).start();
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

    private void link(LinearLayout group, String title, String note, String url) {
        row(group, null, title, note, null, () -> {
            if (url.startsWith("https://")) open(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
        });
    }

    private void drawNews() {
        JSONArray news = list("news.json");
        if (news.length() == 0) {
            empty(R.drawable.ic_news, R.color.info, R.string.no_news);
            return;
        }
        LinearLayout group = group();
        for (int i = 0; i < news.length(); i++) {
            JSONObject item = news.optJSONObject(i);
            link(group, item.optString("title"), item.optString("source") + " · " + ago(item.optLong("time") * 1000), item.optString("url"));
        }
    }

    // ---- Updates ----

    private void drawRelease(JSONObject release) {
        LinearLayout card = card();
        GradientDrawable shape = new GradientDrawable(GradientDrawable.Orientation.TL_BR, new int[] {0xffd8233f, 0xff8d0f33, 0xff0b1033});
        shape.setCornerRadius(ui.dp(20));
        card.setBackground(shape);
        card.addView(bold(getString(R.string.new_version, release.optString("version")), 19, R.color.on_bar));
        if (Updates.isUrgent(release)) card.addView(ui.text(getString(R.string.urgent), 14, R.color.on_bar));
        JSONArray parts = Updates.notes(this, release);
        StringBuilder text = new StringBuilder();
        // The first page only needs a taste of it. The window and the page about updates have all.
        for (int i = 0; i < Math.min(parts.length(), page.equals("home") ? 1 : 100); i++) {
            JSONObject part = parts.optJSONObject(i);
            JSONArray items = part == null ? null : part.optJSONArray("items");
            for (int j = 0; items != null && j < items.length(); j++) text.append("• ").append(items.optString(j)).append('\n');
        }
        if (text.length() > 0) add(card, ui.text(text.toString().trim(), 14, R.color.on_bar), 8);
        TextView go = button(Updates.isLoaded(this, release) ? R.string.o_install : R.string.install, false, () -> offer(release));
        go.setBackground(ui.ripple(ui.rounded(0xffffffff, 25)));
        go.setTextColor(0xff9c0024);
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
        LinearLayout row = ui.row();
        ImageView logo = new ImageView(this);
        logo.setImageResource(R.drawable.logo);
        row.addView(logo, new LinearLayout.LayoutParams(ui.dp(52), ui.dp(52)));
        LinearLayout text = ui.column();
        text.setPadding(ui.dp(14), 0, 0, 0);
        text.addView(bold(getString(R.string.app_version, BuildConfig.VERSION_NAME), 16.5f, R.color.ink));
        text.addView(ui.text(getString(release == null ? R.string.updates_itself : R.string.update_waits), 13.5f, R.color.dim));
        row.addView(text, Ui.fill());
        app.addView(row);
        add(app, button(busy ? R.string.scanning : R.string.check_updates, false, () -> away(() -> {
            JSONObject found = Updates.look(this);
            if (found != null) runOnUiThread(() -> offer(found));
            return found == null ? R.string.up_to_date : 0;
        })), 16);

        LinearLayout defs = card();
        JSONObject about = Defs.about(this);
        JSONObject counts = about.optJSONObject("counts");
        if (counts == null) counts = new JSONObject();
        defs.addView(bold(getString(R.string.definitions), 16.5f, R.color.ink));
        defs.addView(ui.text(getString(R.string.definitions_age, ago(about.optLong("time") * 1000)), 13.5f, R.color.dim));
        LinearLayout numbers = ui.row();
        number(numbers, counts.optInt("sha256") + counts.optInt("sha1") + counts.optInt("md5"), R.string.n_files, R.color.bad);
        number(numbers, counts.optInt("sites"), R.string.n_sites, R.color.info);
        number(numbers, counts.optInt("holes"), R.string.n_holes, R.color.warn);
        add(defs, numbers, 14);
        add(defs, button(busy ? R.string.scanning : R.string.update_definitions, false, () -> away(() -> Defs.update(this) ? R.string.new_definitions : R.string.up_to_date)), 16);
    }

    private void number(LinearLayout row, int count, int name, int color) {
        LinearLayout box = ui.column();
        box.setGravity(Gravity.CENTER);
        box.setBackground(ui.rounded(tint(color), 14));
        box.setPadding(ui.dp(4), ui.dp(11), ui.dp(4), ui.dp(10));
        for (TextView view : new TextView[] {bold(java.text.NumberFormat.getIntegerInstance().format(count), 16.5f, color), ui.text(getString(name), 12, R.color.dim)}) {
            view.setGravity(Gravity.CENTER);
            box.addView(view);
        }
        LinearLayout.LayoutParams params = Ui.fill();
        if (row.getChildCount() > 0) params.setMarginStart(ui.dp(8));
        row.addView(box, params);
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
