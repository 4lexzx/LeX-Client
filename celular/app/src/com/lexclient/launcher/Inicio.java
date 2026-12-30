package com.lexclient.launcher;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.HapticFeedbackConstants;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONException;
import org.json.JSONObject;

import java.io.IOException;

/** La portada de LeX: abre Minecraft con LeX puesto, de un toque. */
public final class Inicio extends Activity {
    private static final String GAME = "com.mojang.minecraftpe";
    /** El más viejo con el que va LeX, como en su manifest.json. */
    private static final String OLDEST = "1.26.71";
    /** La app que carga LeX dentro del juego. */
    private static final String HOST = Entrega.HOST;
    /** Tal como la publican sus autores, en la versión que se ha probado. Si hay otra, avisa ella misma. */
    private static final Descarga HOST_APP = new Descarga("LeviLauncher.apk",
            "https://github.com/LiteLDev/LeviLauncher-Android/releases/download/v1.7.8/LeviLauncher-v1.7.8-release.apk",
            36_271_770, "d73f95e3bf06e6c97e508a1de4780f8776ee816af5610a7b40a13013aaa593d0");
    /** Donde se publica LeX para celular. */
    private static final String WHERE = "https://github.com/4lexzx/LeX-Client/releases/download/celular/";
    private static final String APP = "LeX-Client.apk";
    /** Lo que falta para jugar, en orden. */
    private static final int GAME_STEP = 1, HOST_STEP = 2, LEX_STEP = 3, READY = 4;
    private static final String[] STEPS = {"Minecraft", "LeviLauncher", "LeX"};
    private static final int INSTALL = 7;

    /** La versión nueva de esta app, si la hay, y la última de LeX que ha salido. */
    private static Descarga update;
    private static String latest;
    private static boolean looked;

    private TextView play, state, again, host, sure, renew;
    private LinearLayout steps;
    /** Lo que ha ido mal en la última descarga. */
    private String trouble;
    /** El personaje, y el fondo que lo tapa hasta que está listo. */
    private Personaje hero;
    private View night;
    /** Cómo va el que se ve: con qué skin y qué cosméticos. */
    private String shown;
    private Typeface plain, bold;
    /** Cuándo se pulsó JUGAR: el juego tarda un poco en decir que está abierto. */
    private long started = -60_000;
    /** Hasta cuándo hay que volver delante, por si LeviLauncher se abre otra vez al cerrarse el juego. */
    private long until;
    /** Hasta cuándo se espera a que el juego acabe de cerrarse: tarda un poco. */
    private long closing;
    private boolean front;

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        plain = font(500);
        bold = font(800);
        FrameLayout root = new FrameLayout(this);
        night = new Fondo(this);
        if (Personaje.READY) {
            hero = new Personaje(this, () -> night.animate().alpha(0f).setDuration(260));
            hero.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
            root.addView(hero, fill());
        }
        root.addView(night, fill());

        LinearLayout side = new LinearLayout(this);
        side.setOrientation(LinearLayout.VERTICAL);
        side.setGravity(Gravity.CENTER_VERTICAL);
        side.setPadding(dp(64), 0, 0, 0);
        root.addView(side, fill());

        LinearLayout name = new LinearLayout(this);
        name.setGravity(Gravity.CENTER_VERTICAL);
        ImageView wolf = new ImageView(this);
        wolf.setImageResource(R.drawable.lobo);
        name.addView(wolf, new LinearLayout.LayoutParams(dp(68), dp(68)));
        TextView title = text("LeX Client", 36, bold, Color.WHITE);
        title.setPadding(dp(16), 0, 0, 0);
        name.addView(title);
        side.addView(name);
        TextView about = text("Tu Minecraft con cosméticos, módulos y overlays", 14.5f, plain, 0xFFA9B4C8);
        about.setPadding(dp(2), dp(10), 0, dp(24));
        side.addView(about);

        steps = new LinearLayout(this);
        for (String ignored : STEPS) {
            TextView one = text("", 13, plain, Color.WHITE);
            one.setGravity(Gravity.CENTER);
            one.setPadding(dp(13), 0, dp(13), 0);
            LinearLayout.LayoutParams at = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, dp(32));
            at.setMargins(0, 0, dp(8), dp(14));
            steps.addView(one, at);
        }
        side.addView(steps);

        play = text("JUGAR", 21, bold, Color.WHITE);
        play.setGravity(Gravity.CENTER);
        play.setLetterSpacing(0.06f);
        // Los textos largos se encogen para caber en una línea.
        play.setPadding(dp(18), 0, dp(18), 0);
        play.setMaxLines(1);
        play.setAutoSizeTextTypeUniformWithConfiguration(13, 21, 1, TypedValue.COMPLEX_UNIT_SP);
        GradientDrawable shape = new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM, new int[] {0xFF4BA3E3, 0xFF2F7FC4});
        shape.setCornerRadius(dp(18));
        play.setBackground(new RippleDrawable(ColorStateList.valueOf(0x55FFFFFF), shape, null));
        play.setOnClickListener(v -> {
            v.performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY);
            play();
        });
        side.addView(play, new LinearLayout.LayoutParams(dp(300), dp(66)));
        state = text("", 12.5f, plain, 0xFF7E8BA3);
        state.setPadding(dp(4), dp(12), 0, dp(20));
        side.addView(state);

        LinearLayout more = new LinearLayout(this);
        more.addView(again = small("Instalar LeX", v -> deliver()));
        more.addView(host = small("LeviLauncher", v -> openHost()));
        more.addView(sure = small("Ya lo tengo puesto", v -> launch()));
        more.addView(renew = small("Actualizar la app", v -> fetch(update)));
        side.addView(more);
        setContentView(root);
        // Si el sistema la había cerrado mientras se jugaba, la vuelta llega por aquí.
        if (saved == null) back(getIntent());
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        back(intent);
    }

    /** El juego se acaba de cerrar. */
    private void back(Intent intent) {
        if (!"com.lexclient.launcher.VUELTA".equals(intent.getAction())) return;
        until = SystemClock.elapsedRealtime() + 7_000;
        closing = SystemClock.elapsedRealtime() + 25_000;
        started = -60_000;
        play.postDelayed(this::stay, 1_200);
    }

    /** Se pone delante si algo la ha tapado, unos segundos después de salir del juego. */
    private void stay() {
        if (SystemClock.elapsedRealtime() > until) return;
        if (!front) startActivity(new Intent(this, Inicio.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_NO_ANIMATION));
        play.postDelayed(this::stay, 500);
    }

    /** Tu personaje, con la skin y los cosméticos que llevas; hasta que se sepa, uno de muestra. */
    private void dress() {
        String me = Entrega.me(this);
        if (hero == null || me.equals(shown)) return;
        shown = me;
        new Thread(() -> {
            if (!Personaje.prepara(me.isEmpty() ? null : Entrega.skin(this), me.substring(me.indexOf('|') + 1))) return;
            runOnUiThread(() -> {
                if (isDestroyed() || !me.equals(shown)) {
                    if (shown == null) Personaje.suelta();
                    return;
                }
                night.animate().alpha(1f).setDuration(night.getAlpha() < 1f ? 160 : 0).withEndAction(hero::swap);
            });
        }, "lex-personaje").start();
    }

    @Override
    protected void onPause() {
        super.onPause();
        front = false;
    }

    @Override
    protected void onStart() {
        super.onStart();
        Entrega.arrived = () -> runOnUiThread(this::dress);
        if (hero != null) hero.onResume();
        dress();
        look();
    }

    @Override
    protected void onStop() {
        super.onStop();
        Entrega.arrived = null;
        if (hero == null) return;
        // Mientras se juega, toda la memoria es para el juego.
        night.animate().cancel();
        night.setAlpha(1f);
        hero.onPause();
        shown = null;
        Personaje.suelta();
    }

    @Override
    protected void onResume() {
        super.onResume();
        front = true;
        hideBars();
        show();
    }

    @Override
    public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (focused) hideBars();
    }

    @SuppressWarnings("deprecation")
    private void hideBars() {
        View all = getWindow().getDecorView();
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
            all.setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
            return;
        }
        getWindow().setDecorFitsSystemWindows(false);
        WindowInsetsController c = all.getWindowInsetsController();
        if (c != null) {
            c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            c.hide(WindowInsets.Type.systemBars());
        }
    }

    /** Qué versión hay puesta de una app, o nada. */
    private String version(String app) {
        try {
            String v = getPackageManager().getPackageInfo(app, 0).versionName;
            return v == null ? "" : v;
        } catch (PackageManager.NameNotFoundException e) {
            return null;
        }
    }

    /** Por dónde se va: lo primero que falta, o ya nada. */
    private int step() {
        String game = version(GAME);
        if (game == null || newer(OLDEST, game)) return GAME_STEP;
        if (version(HOST) == null) return HOST_STEP;
        boolean opening = SystemClock.elapsedRealtime() - started < 8_000;
        return opening || Entrega.opened(this) != null || Entrega.reads(this) > 1 ? READY : LEX_STEP;
    }

    private void say(String button, String about) {
        play.setText(button);
        state.setText(about);
    }

    private static void see(View what, boolean yes) {
        what.setVisibility(yes ? View.VISIBLE : View.GONE);
    }

    /** Lo que toca ahora. El botón grande siempre hace lo siguiente que falta. */
    private void show() {
        String game = version(GAME), lex = Entrega.opened(this);
        boolean playing = Entrega.playing(this);
        int step = step();
        see(steps, step != READY);
        for (int i = 0; i < STEPS.length; i++) {
            TextView one = (TextView) steps.getChildAt(i);
            boolean past = i + 1 < step, now = i + 1 == step;
            one.setText((past ? "✓" : i + 1) + "  " + STEPS[i]);
            one.setTextColor(past ? 0xFF86DDAE : now ? Color.WHITE : 0xFF7E8BA3);
            GradientDrawable shape = new GradientDrawable();
            shape.setColor(now ? 0x554BA3E3 : 0x14FFFFFF);
            shape.setCornerRadius(dp(10));
            one.setBackground(shape);
        }
        see(again, step == READY);
        see(host, step == READY);
        see(sure, step == LEX_STEP);
        see(renew, update != null && step == READY);
        if (update != null) renew.setText(update.done() < 0 ? "Actualizar la app (" + update.size() + ")" : "Descargando… " + update.done() + " %");
        if (step > HOST_STEP) Descarga.forget(getCacheDir(), HOST_APP.name);
        boolean bringing = HOST_APP.done() >= 0 || update != null && update.done() >= 0;
        // Cuánto falta para mirar otra vez cómo va, si algo está cambiando.
        int soon = bringing ? 300 : 0;
        play.setEnabled(true);
        if (step == GAME_STEP && game == null) {
            say("INSTALAR MINECRAFT", "Primero hace falta tu Minecraft, el de Google Play");
        } else if (step == GAME_STEP) {
            say("ACTUALIZAR MINECRAFT", "LeX va con Minecraft " + OLDEST + " o posterior, y tú tienes el " + game);
        } else if (step == HOST_STEP && HOST_APP.done() >= 0) {
            say("DESCARGANDO… " + HOST_APP.done() + " %", "Quédate aquí mientras baja de su página oficial.\nDespués Android te preguntará: permítelo y toca Instalar");
            play.setEnabled(false);
        } else if (step == HOST_STEP && HOST_APP.ready(getCacheDir())) {
            say("INSTALAR", "Ya está descargado. Si Android pide permiso para que LeX\ninstale apps, actívalo, vuelve y toca Instalar");
        } else if (step == HOST_STEP) {
            say("PREPARAR LEX", trouble != null ? trouble + ". Toca para seguir por donde iba"
                    : "Pone LeviLauncher, la app gratuita con la que LeX abre Minecraft.\nSolo se hace la primera vez (" + HOST_APP.size() + ")");
        } else if (step == LEX_STEP) {
            say("PONER LEX", Entrega.reads(this) == 0 ? "Último paso: en LeviLauncher toca Aceptar y Confirmar, y vuelve aquí"
                    : "Falta tocar Confirmar en LeviLauncher.\nSi ya lo hiciste, toca «Ya lo tengo puesto»");
        } else if (lex == null && SystemClock.elapsedRealtime() - Entrega.read < 8_000) {
            // Con el juego abierto a medio copiar, LeX no entraría.
            say("PONIENDO LEX…", "LeviLauncher lo está guardando: es un momento");
            play.setEnabled(false);
            soon = 500;
        } else if (playing && SystemClock.elapsedRealtime() < closing) {
            play.setText("CERRANDO…");
            play.setEnabled(false);
            soon = 250;
        } else if (!playing && SystemClock.elapsedRealtime() - started < 8_000) {
            play.setText("ABRIENDO…");
            play.setEnabled(false);
            soon = 700;
        } else {
            if (hero != null) Personaje.corre(false);
            play.setText(playing ? "VOLVER AL JUEGO" : "JUGAR");
            boolean behind = lex != null && latest != null && newer(latest, lex);
            state.setText(lex == null ? "Ya está todo. La primera vez Minecraft tarda más en abrir"
                    : "Minecraft " + game + "  ·  LeX " + lex + (behind ? "  ·  ya salió la " + latest : ""));
        }
        play.setKeepScreenOn(bringing);
        play.removeCallbacks(refresh);
        if (soon > 0) play.postDelayed(refresh, soon);
    }

    private final Runnable refresh = this::show;

    /** Mira si hay algo nuevo. LeX se actualiza él solo dentro del juego; esta app, con su botón. */
    private void look() {
        if (looked) return;
        looked = true;
        new Thread(() -> {
            try {
                JSONObject list = new JSONObject(Descarga.text(WHERE + "novedades.json"));
                latest = list.getString("version");
                JSONObject app = list.optJSONObject("app");
                if (app != null && newer(app.getString("version"), version(getPackageName()))) {
                    update = new Descarga(APP, WHERE + APP, app.getLong("bytes"), app.getString("sha256"));
                } else {
                    Descarga.forget(getCacheDir(), APP);
                }
                runOnUiThread(this::show);
            } catch (IOException | JSONException e) {
                // Sin conexión no hay nada que contar: se mira otra vez al volver.
                looked = false;
            }
        }, "lex-novedades").start();
    }

    /** Trae una app y se la da a Android, que pregunta antes de instalarla. */
    private void fetch(Descarga app) {
        if (app.ready(getCacheDir())) {
            install(app);
            return;
        }
        trouble = null;
        app.start(getCacheDir(), bad -> runOnUiThread(() -> {
            trouble = bad;
            if (bad != null && app != HOST_APP) Toast.makeText(this, bad + ".", Toast.LENGTH_LONG).show();
            show();
            if (bad == null && front) install(app);
        }));
        show();
    }

    @SuppressWarnings("deprecation")
    private void install(Descarga app) {
        Intent what = new Intent(Intent.ACTION_INSTALL_PACKAGE)
                .setDataAndType(Entrega.app(app.name), Entrega.APP_TYPE)
                // Al terminar vuelve aquí, sin preguntar si se quiere abrir.
                .putExtra(Intent.EXTRA_RETURN_RESULT, true)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        try {
            startActivityForResult(what, INSTALL);
        } catch (ActivityNotFoundException | SecurityException e) {
            Toast.makeText(this, "Este celular no deja instalar apps desde LeX.", Toast.LENGTH_LONG).show();
        }
    }

    @Override
    protected void onActivityResult(int what, int how, Intent more) {
        super.onActivityResult(what, how, more);
        // Con LeviLauncher puesto, lo siguiente es darle LeX.
        if (what == INSTALL && step() == LEX_STEP) deliver();
    }

    /** Si una versión va después de otra: 0.10.0 es más nueva que 0.9.2. */
    private static boolean newer(String one, String other) {
        String[] a = one.split("\\."), b = other.split("\\.");
        for (int i = 0; i < Math.max(a.length, b.length); i++) {
            int x = i < a.length ? part(a[i]) : 0, y = i < b.length ? part(b[i]) : 0;
            if (x != y) return x > y;
        }
        return false;
    }

    private static int part(String number) {
        try {
            return Integer.parseInt(number);
        } catch (NumberFormatException e) {
            return 0;
        }
    }

    private void play() {
        switch (step()) {
            case GAME_STEP:
                open(new Intent(Intent.ACTION_VIEW, Uri.parse("https://play.google.com/store/apps/details?id=" + GAME)));
                break;
            case HOST_STEP:
                Entrega.gone(this);
                fetch(HOST_APP);
                break;
            case LEX_STEP:
                deliver();
                break;
            default:
                // Minecraft se cierra si lo abren dos veces: con él abierto, esta entrada solo lo trae delante.
                if (Entrega.playing(this)) open(new Intent(Intent.ACTION_VIEW).setClassName(HOST, HOST + ".ui.activities.IntentHandler"));
                else launch();
        }
    }

    /** Lo mismo que hace un acceso directo de LeviLauncher: abre el juego sin pasar por sus menús. */
    private void launch() {
        play.setText("ABRIENDO…");
        play.setEnabled(false);
        if (hero != null) Personaje.corre(true);
        started = SystemClock.elapsedRealtime();
        until = closing = 0;
        Entrega.opening(this);
        // Con esto LeX, desde dentro del juego, puede contar aquí que ya está puesto.
        grantUriPermission(HOST, Entrega.LEX_URI, Intent.FLAG_GRANT_READ_URI_PERMISSION);
        open(new Intent("org.levimc.launcher.action.LAUNCH_INSTANCE_SHORTCUT")
                .setClassName(HOST, HOST + ".ui.activities.MainActivity")
                .putExtra("org.levimc.launcher.extra.SHORTCUT_INSTANCE_TYPE", "installed")
                .putExtra("org.levimc.launcher.extra.SHORTCUT_INSTANCE_KEY", GAME)
                .addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP | Intent.FLAG_ACTIVITY_SINGLE_TOP));
        overridePendingTransition(android.R.anim.fade_in, android.R.anim.fade_out);
    }

    /** Le pasa LeX a LeviLauncher, que pregunta antes de ponerlo. */
    private void deliver() {
        if (Entrega.playing(this)) {
            Toast.makeText(this, "Primero cierra el juego.", Toast.LENGTH_LONG).show();
            return;
        }
        Entrega.delivering(this);
        // Se lee encima de LeviLauncher, mientras pregunta.
        if (Entrega.opened(this) == null) Toast.makeText(this, "Toca Aceptar y Confirmar. Después vuelve a LeX.", Toast.LENGTH_LONG).show();
        open(new Intent(Intent.ACTION_VIEW)
                .setDataAndType(Entrega.LEX_URI, "application/octet-stream")
                .setClassName(HOST, HOST + ".ui.activities.IntentHandler")
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
    }

    private void openHost() {
        Intent menu = getPackageManager().getLaunchIntentForPackage(HOST);
        if (menu != null) open(menu);
    }

    private void open(Intent what) {
        try {
            startActivity(what.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        } catch (ActivityNotFoundException | SecurityException e) {
            Toast.makeText(this, "No se pudo abrir. Prueba a actualizar LeviLauncher.", Toast.LENGTH_LONG).show();
            show();
        }
    }

    private Typeface font(int weight) {
        return new Typeface.Builder(getAssets(), "Inter.ttf").setFontVariationSettings("'wght' " + weight).setFallback("sans-serif").build();
    }

    private TextView text(String s, float size, Typeface font, int color) {
        TextView t = new TextView(this);
        t.setText(s);
        t.setTextSize(size);
        t.setTypeface(font);
        t.setTextColor(color);
        return t;
    }

    private TextView small(String s, View.OnClickListener act) {
        TextView t = text(s, 13, plain, 0xFFCAD3E3);
        t.setGravity(Gravity.CENTER);
        t.setPadding(dp(18), 0, dp(18), 0);
        GradientDrawable shape = new GradientDrawable();
        shape.setColor(0x1FFFFFFF);
        shape.setCornerRadius(dp(13));
        t.setBackground(new RippleDrawable(ColorStateList.valueOf(0x33FFFFFF), shape, null));
        t.setOnClickListener(act);
        LinearLayout.LayoutParams at = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, dp(44));
        at.setMarginEnd(dp(10));
        t.setLayoutParams(at);
        return t;
    }

    private static FrameLayout.LayoutParams fill() {
        return new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT);
    }

    private int dp(float v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }
}
