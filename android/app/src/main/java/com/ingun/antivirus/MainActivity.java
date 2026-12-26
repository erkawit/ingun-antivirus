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

/** The window: four pages with the tabs below. */
public final class MainActivity extends Activity {
    private static final int PICK = 1;
    private static final String[] PAGES = {"home", "holes", "news", "update"};
    private static final int[] NAMES = {R.string.home, R.string.holes, R.string.news, R.string.update};
    private static final int[] ICONS = {R.drawable.ic_home, R.drawable.ic_holes, R.drawable.ic_news, R.drawable.ic_update};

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
        draw();
    }

    @SuppressWarnings("deprecation")
    private void take(Intent intent) {
        String wanted = intent.getStringExtra("page");
        for (String each : PAGES) if (each.equals(wanted)) page = each;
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
        switch (page) {
            case "holes" -> drawHoles();
            case "news" -> drawNews();
            case "update" -> drawUpdate();
            default -> drawHome();
        }
        tabs.removeAllViews();
        for (int i = 0; i < PAGES.length; i++) {
            String to = PAGES[i];
            boolean here = to.equals(page);
            LinearLayout tab = ui.column();
            tab.setGravity(Gravity.CENTER);
            tab.setMinimumHeight(ui.dp(58));
            tab.setBackground(ui.ripple(null));
            ImageView icon = new ImageView(this);
            icon.setImageResource(ICONS[i]);
            icon.setImageTintList(ColorStateList.valueOf(ui.color(here ? R.color.accent : R.color.dim)));
            tab.addView(icon, new LinearLayout.LayoutParams(ui.dp(24), ui.dp(24)));
            TextView name = ui.text(getString(NAMES[i]), 12, here ? R.color.ink : R.color.dim);
            name.setGravity(Gravity.CENTER);
            if (here) name.setTypeface(Typeface.DEFAULT_BOLD);
            tab.addView(name);
            tab.setSelected(here);
            tab.setOnClickListener(v -> {
                page = to;
                said = null;
                draw();
                scroll.scrollTo(0, 0);
            });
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
        long time = store.getLong("scanned", 0);
        JSONObject release = Updates.known(this);
        if (release != null) drawRelease(release);

        LinearLayout hero = card();
        hero.setGravity(Gravity.CENTER_HORIZONTAL);
        ImageView logo = new ImageView(this);
        logo.setImageResource(R.drawable.logo);
        hero.addView(logo, new LinearLayout.LayoutParams(ui.dp(116), ui.dp(116)));
        String title = scanning ? getString(R.string.scanning) : !found.isEmpty() ? getString(R.string.found, found.size()) : getString(time == 0 ? R.string.never : R.string.safe);
        TextView big = bold(title, 22, scanning ? R.color.ink : !found.isEmpty() ? R.color.bad : time == 0 ? R.color.ink : R.color.good);
        big.setGravity(Gravity.CENTER);
        add(hero, big, 10);
        TextView note = ui.text(!found.isEmpty() ? getString(R.string.found_note) : time == 0 ? getString(R.string.never_note) : getString(R.string.safe_note, store.getInt("count", 0)) + "\n" + ago(time), 14, R.color.dim);
        note.setGravity(Gravity.CENTER);
        add(hero, note, 4);
        TextView scan = button(scanning ? R.string.scanning : R.string.scan_apps, true, this::scan);
        scan.setEnabled(!scanning);
        add(hero, scan, 16);
        TextView file = button(busy ? R.string.scanning : R.string.scan_file, false, () -> startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"), PICK));
        file.setEnabled(!busy);
        add(hero, file, 8);
        if (said != null) {
            TextView answer = bold(said, 15, saidColor);
            answer.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
            add(hero, answer, 14);
        }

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
                List<Scanner.Finding> found = scanner.apps(0, Store.trusted(this), () -> false);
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
        java.util.regex.Matcher address = java.util.regex.Pattern.compile("(?:https?://)?(?:[^\\s/@]*@)?([\\p{L}\\p{N}_-]+(?:\\.[\\p{L}\\p{N}_-]+)+)").matcher(text);
        String host = "";
        try {
            if (address.find()) host = java.net.IDN.toASCII(address.group(1));
        } catch (IllegalArgumentException e) {
            android.util.Log.w("IngUn", "not an address", e);
        }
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

        LinearLayout browser = card();
        LinearLayout row = ui.row();
        LinearLayout text = ui.column();
        text.addView(bold(getString(R.string.browser), 16, R.color.ink));
        text.addView(ui.text(getString(R.string.browser_note), 14, R.color.dim));
        row.addView(text, Ui.fill());
        Switch flip = new Switch(this);
        flip.setChecked(Store.of(this).getBoolean("browser", true));
        flip.setContentDescription(getString(R.string.browser));
        flip.setMinimumHeight(ui.dp(48));
        flip.setOnCheckedChangeListener((v, on) -> Store.of(this).edit().putBoolean("browser", on).apply());
        row.addView(flip);
        browser.addView(row);
        content.addView(ui.text(getString(R.string.about), 13, R.color.dim));
    }

    private interface Task {
        int run() throws IOException;
    }

    /** Runs something that needs the network and says how it went. */
    private void away(Task task) {
        if (busy) return;
        busy = true;
        draw();
        new Thread(() -> {
            int text;
            try {
                text = task.run();
            } catch (IOException | RuntimeException e) {
                android.util.Log.w("IngUn", "no connection", e);
                text = R.string.no_connection;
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
