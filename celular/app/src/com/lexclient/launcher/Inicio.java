package com.lexclient.launcher;

import android.app.Activity;
import android.app.AlertDialog;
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

/** La portada de LeX: abre Minecraft con LeX puesto, de un toque. */
public final class Inicio extends Activity {
    private static final String GAME = "com.mojang.minecraftpe";
    /** La app que carga LeX dentro del juego. */
    private static final String HOST = Entrega.HOST;
    private static final String HOST_PAGE = "https://github.com/LiteLDev/LeviLauncher-Android/releases/latest";
    /** Donde se publica LeX para celular. */
    private static final String PAGE = "https://github.com/4lexzx/LeX-Client/releases/tag/celular";

    private TextView play, state, renew;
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
        about.setPadding(dp(2), dp(10), 0, dp(26));
        side.addView(about);

        play = text("JUGAR", 21, bold, Color.WHITE);
        play.setGravity(Gravity.CENTER);
        play.setLetterSpacing(0.06f);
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
        more.addView(small("Instalar LeX", v -> deliver()));
        more.addView(small("LeviLauncher", v -> openHost()));
        renew = small("Actualizar la app", v -> open(new Intent(Intent.ACTION_VIEW, Uri.parse(PAGE))));
        renew.setVisibility(View.GONE);
        more.addView(renew);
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

    /** Lo que falta para jugar, si falta algo. */
    private void show() {
        String game = version(GAME), host = version(HOST), lex = Entrega.opened(this);
        boolean playing = Entrega.playing(this);
        play.setEnabled(true);
        if (game == null) {
            play.setText("INSTALAR MINECRAFT");
            state.setText("Hace falta tener Minecraft instalado desde Google Play");
        } else if (host == null) {
            play.setText("INSTALAR LEVILAUNCHER");
            state.setText("LeX entra en el juego con LeviLauncher, una app gratuita. Se instala una vez");
        } else if (playing && SystemClock.elapsedRealtime() < closing) {
            play.setText("CERRANDO…");
            play.setEnabled(false);
            play.postDelayed(this::show, 250);
        } else if (!playing && SystemClock.elapsedRealtime() - started < 8_000) {
            play.setText("ABRIENDO…");
            play.setEnabled(false);
            play.postDelayed(this::show, 700);
        } else {
            if (hero != null) Personaje.corre(false);
            play.setText(playing ? "VOLVER AL JUEGO" : "JUGAR");
            state.setText("Minecraft " + game + (lex == null ? "" : "  ·  LeX " + lex));
        }
        // LeX se actualiza solo dentro del juego; esta app no, y ha de conocer los cosméticos nuevos.
        renew.setVisibility(lex != null && newer(lex, version(getPackageName())) ? View.VISIBLE : View.GONE);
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
        if (version(GAME) == null) {
            open(new Intent(Intent.ACTION_VIEW, Uri.parse("https://play.google.com/store/apps/details?id=" + GAME)));
        } else if (version(HOST) == null) {
            open(new Intent(Intent.ACTION_VIEW, Uri.parse(HOST_PAGE)));
        } else if (Entrega.playing(this)) {
            // Minecraft se cierra si lo abren dos veces: esta entrada solo lo trae delante.
            open(new Intent(Intent.ACTION_VIEW).setClassName(HOST, HOST + ".ui.activities.IntentHandler"));
        } else if (Entrega.opened(this) == null) {
            // Aún no se ha abierto nunca con LeX: puede que falte ponerlo.
            new AlertDialog.Builder(this, R.style.Aviso)
                    .setTitle("¿Primera vez con LeX?")
                    .setMessage("Instálalo y, cuando LeviLauncher te lo pregunte, confirma. Después vuelve aquí y pulsa JUGAR.")
                    .setPositiveButton("Instalar LeX", (d, w) -> deliver())
                    .setNegativeButton("Ya lo tengo, jugar", (d, w) -> launch())
                    .show();
        } else {
            launch();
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
        if (version(HOST) == null) {
            play();
            return;
        }
        if (Entrega.playing(this)) {
            Toast.makeText(this, "Primero cierra el juego.", Toast.LENGTH_LONG).show();
            return;
        }
        open(new Intent(Intent.ACTION_VIEW)
                .setDataAndType(Entrega.LEX_URI, "application/octet-stream")
                .setClassName(HOST, HOST + ".ui.activities.IntentHandler")
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
    }

    private void openHost() {
        Intent host = getPackageManager().getLaunchIntentForPackage(HOST);
        open(host != null ? host : new Intent(Intent.ACTION_VIEW, Uri.parse(HOST_PAGE)));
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
