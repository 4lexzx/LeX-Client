package com.lexclient.launcher;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Context;
import android.content.SharedPreferences;
import android.content.res.AssetFileDescriptor;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.graphics.BitmapFactory;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.ParcelFileDescriptor;
import android.os.SystemClock;
import android.provider.OpenableColumns;
import android.widget.Toast;

import java.io.File;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.io.RandomAccessFile;
import java.nio.channels.FileLock;
import java.nio.channels.OverlappingFileLockException;
import java.nio.file.Files;

/**
 * Entrega el archivo de LeX a LeviLauncher, y sabe por LeX qué versión se ha abierto, si el
 * juego lo está y cómo vas tú: con qué skin y qué cosméticos.
 */
public final class Entrega extends ContentProvider {
    static final String LEX = "LeX-Client.mcmod";
    static final Uri LEX_URI = Uri.parse("content://com.lexclient.launcher/" + LEX);
    private static final Uri PLAYING_URI = Uri.parse("content://com.lexclient.launcher/jugando");
    private static final Uri SKIN_URI = Uri.parse("content://com.lexclient.launcher/skin");
    /** Las apps que se han descargado, para dárselas a Android. */
    private static final Uri APPS_URI = Uri.parse("content://com.lexclient.launcher/app");
    static final String APP_TYPE = "application/vnd.android.package-archive";
    static final String HOST = "org.levimc.launcher";
    private static final String STORE = "lex", VERSION = "version", OURS = "nuestro", ME = "personaje", READS = "lecturas";
    private static final long MOST = 2 << 20;

    /** Lo que hay que hacer si cambia tu personaje con la app delante. */
    static volatile Runnable arrived;
    /** Cuándo empezó LeviLauncher a leer LeX por última vez. */
    static volatile long read = -60_000;

    private static SharedPreferences store(Context context) {
        return context.getSharedPreferences(STORE, Context.MODE_PRIVATE);
    }

    /** La última versión de LeX con la que se abrió el juego, o nada si nunca. */
    static String opened(Context context) {
        return store(context).getString(VERSION, null);
    }

    /**
     * El juego se abre desde aquí, así que al salir hay que volver aquí. Si no llega a contar que
     * se ha abierto con LeX, es que no estaba puesto: habrá que entregarlo otra vez.
     */
    static void opening(Context context) {
        store(context).edit().putBoolean(OURS, true).remove(READS).apply();
    }

    /**
     * Cuántas veces ha leído LeviLauncher el archivo de LeX: una para revisarlo antes de
     * preguntar, y otra para quedárselo cuando se confirma.
     */
    static int reads(Context context) {
        return store(context).getInt(READS, 0);
    }

    /** Se le va a dar LeX. */
    static void delivering(Context context) {
        store(context).edit().remove(READS).apply();
    }

    /** Sin LeviLauncher tampoco está el LeX que tenía puesto. */
    static void gone(Context context) {
        store(context).edit().remove(READS).remove(VERSION).apply();
    }

    /** La dirección de una app descargada. */
    static Uri app(String name) {
        return APPS_URI.buildUpon().appendPath(name).build();
    }

    /** Qué app descargada es, si es una. */
    private File appFile(Uri uri) {
        String name = uri.getLastPathSegment();
        boolean good = name != null && name.matches("[A-Za-z-]+\\.apk") && app(name).equals(uri);
        return good ? new File(getContext().getCacheDir(), name) : null;
    }

    private static File skinFile(Context context) {
        return new File(context.getFilesDir(), "skin.png");
    }

    /** Tu skin, como la tiene el juego, o nada. */
    static byte[] skin(Context context) {
        try {
            return Files.readAllBytes(skinFile(context).toPath());
        } catch (IOException e) {
            return null;
        }
    }

    /**
     * Cómo vas: un nombre que cambia con cada skin y cada ropa, una barra y tus cosméticos,
     * separados por comas. Vacío si aún no se sabe.
     */
    static String me(Context context) {
        String me = store(context).getString(ME, "");
        return skinFile(context).isFile() ? me : "";
    }

    private File newSkin() {
        return new File(getContext().getFilesDir(), "skin.nueva");
    }

    /** Si ha llegado entera y es una skin, desde ahora vas así. */
    private boolean accept(String me) {
        File fresh = newSkin();
        BitmapFactory.Options about = new BitmapFactory.Options();
        about.inJustDecodeBounds = true;
        if (fresh.length() > 0 && fresh.length() <= MOST) BitmapFactory.decodeFile(fresh.getPath(), about);
        boolean good = "image/png".equals(about.outMimeType) && about.outWidth >= 64 && about.outWidth <= 1024 && (about.outHeight == about.outWidth || about.outHeight * 2 == about.outWidth);
        if (!good || !fresh.renameTo(skinFile(getContext()))) {
            fresh.delete();
            return false;
        }
        store(getContext()).edit().putString(ME, me).apply();
        Runnable tell = arrived;
        if (tell != null) tell.run();
        return true;
    }

    private static File mark(Context context) {
        return new File(context.getFilesDir(), "jugando");
    }

    /** Si el juego está abierto con LeX, que mientras tanto tiene este archivo bloqueado. */
    static boolean playing(Context context) {
        try (RandomAccessFile file = new RandomAccessFile(mark(context), "rw"); FileLock free = file.getChannel().tryLock()) {
            return free == null;
        } catch (IOException | OverlappingFileLockException e) {
            return false;
        }
    }

    @Override
    public boolean onCreate() {
        return true;
    }

    private boolean fromGame() {
        return HOST.equals(getCallingPackage());
    }

    /**
     * LeX, dentro del juego, dice que se ha abierto, y se le contesta cómo se sabía que ibas;
     * que se cierra, y si se le contesta algo se vuelve aquí; o cómo vas ahora, con la skin ya
     * dejada en su sitio.
     */
    @Override
    public Bundle call(String method, String version, Bundle extras) {
        if (!fromGame()) return null;
        SharedPreferences store = store(getContext());
        // No se acepta nada que no sea una versión.
        if ("abierto".equals(method) && version != null && version.matches("[0-9.]{1,16}")) {
            store.edit().putString(VERSION, version).apply();
            Bundle has = new Bundle();
            String me = me(getContext());
            has.putString(ME, me.substring(0, Math.max(0, me.indexOf('|'))));
            return has;
        }
        if (ME.equals(method) && version != null && version.matches("[0-9a-f.-]{1,60}\\|[a-z0-9,-]{0,400}") && accept(version)) {
            return new Bundle();
        }
        if ("cerrado".equals(method) && store.getBoolean(OURS, false)) {
            store.edit().remove(OURS).apply();
            return new Bundle();
        }
        return null;
    }

    private AssetFileDescriptor lex(Uri uri) throws FileNotFoundException {
        if (!LEX_URI.equals(uri)) throw new FileNotFoundException();
        try {
            if (fromGame()) {
                int reads = reads(getContext()) + 1;
                store(getContext()).edit().putInt(READS, reads).apply();
                read = SystemClock.elapsedRealtime();
                // La primera vez no se sabe que hay que volver.
                if (reads == 2 && opened(getContext()) == null) new Handler(Looper.getMainLooper()).postDelayed(this::remind, 3_500);
            }
            return getContext().getAssets().openFd(LEX);
        } catch (IOException e) {
            throw new FileNotFoundException(e.getMessage());
        }
    }

    private void remind() {
        Toast.makeText(getContext(), "Cuando termine, vuelve a LeX y toca JUGAR.", Toast.LENGTH_LONG).show();
    }

    /** Lo que pesa LeX. */
    private long size() {
        try (AssetFileDescriptor file = getContext().getAssets().openFd(LEX)) {
            return file.getLength();
        } catch (IOException e) {
            return -1;
        }
    }

    @Override
    public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        File app = appFile(uri);
        // Son las que publican sus autores: no hay nada que esconder, pero solo se leen.
        if (app != null && "r".equals(mode)) return ParcelFileDescriptor.open(app, ParcelFileDescriptor.MODE_READ_ONLY);
        if (!fromGame()) throw new FileNotFoundException();
        if (SKIN_URI.equals(uri) && "w".equals(mode)) {
            return ParcelFileDescriptor.open(newSkin(), ParcelFileDescriptor.MODE_CREATE | ParcelFileDescriptor.MODE_TRUNCATE | ParcelFileDescriptor.MODE_WRITE_ONLY);
        }
        if (!PLAYING_URI.equals(uri)) throw new FileNotFoundException();
        return ParcelFileDescriptor.open(mark(getContext()), ParcelFileDescriptor.MODE_CREATE | ParcelFileDescriptor.MODE_READ_WRITE);
    }

    @Override
    public AssetFileDescriptor openAssetFile(Uri uri, String mode) throws FileNotFoundException {
        if (PLAYING_URI.equals(uri) || SKIN_URI.equals(uri) || appFile(uri) != null) return super.openAssetFile(uri, mode);
        if (!"r".equals(mode)) throw new FileNotFoundException("solo se lee");
        return lex(uri);
    }

    @Override
    public String getType(Uri uri) {
        return appFile(uri) != null ? APP_TYPE : "application/octet-stream";
    }

    @Override
    public Cursor query(Uri uri, String[] columns, String where, String[] args, String order) {
        String[] all = columns != null ? columns : new String[] {OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE};
        MatrixCursor found = new MatrixCursor(all, 1);
        File app = appFile(uri);
        String name = app == null ? LEX : app.getName();
        // Con otra dirección no hay nada que contar.
        long size = app != null ? app.length() : LEX_URI.equals(uri) ? size() : -1;
        if (size < 0) return found;
        Object[] row = new Object[all.length];
        for (int i = 0; i < all.length; i++) {
            if (OpenableColumns.DISPLAY_NAME.equals(all[i])) row[i] = name;
            if (OpenableColumns.SIZE.equals(all[i])) row[i] = size;
        }
        found.addRow(row);
        return found;
    }

    @Override
    public Uri insert(Uri uri, ContentValues values) {
        return null;
    }

    @Override
    public int delete(Uri uri, String where, String[] args) {
        return 0;
    }

    @Override
    public int update(Uri uri, ContentValues values, String where, String[] args) {
        return 0;
    }
}
