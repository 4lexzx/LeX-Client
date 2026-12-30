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
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;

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
    static final String HOST = "org.levimc.launcher";
    private static final String STORE = "lex", VERSION = "version", OURS = "nuestro", ME = "personaje";
    private static final long MOST = 2 << 20;

    /** Lo que hay que hacer si cambia tu personaje con la app delante. */
    static volatile Runnable arrived;

    /** La última versión de LeX con la que se abrió el juego, o nada si nunca. */
    static String opened(Context context) {
        return context.getSharedPreferences(STORE, Context.MODE_PRIVATE).getString(VERSION, null);
    }

    /** El juego se abre desde aquí, así que al salir hay que volver aquí. */
    static void opening(Context context) {
        context.getSharedPreferences(STORE, Context.MODE_PRIVATE).edit().putBoolean(OURS, true).apply();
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
        String me = context.getSharedPreferences(STORE, Context.MODE_PRIVATE).getString(ME, "");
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
        getContext().getSharedPreferences(STORE, Context.MODE_PRIVATE).edit().putString(ME, me).apply();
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
        SharedPreferences store = getContext().getSharedPreferences(STORE, Context.MODE_PRIVATE);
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
            return getContext().getAssets().openFd(LEX);
        } catch (IOException e) {
            throw new FileNotFoundException(e.getMessage());
        }
    }

    @Override
    public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        if (!fromGame()) throw new FileNotFoundException();
        if (SKIN_URI.equals(uri) && "w".equals(mode)) {
            return ParcelFileDescriptor.open(newSkin(), ParcelFileDescriptor.MODE_CREATE | ParcelFileDescriptor.MODE_TRUNCATE | ParcelFileDescriptor.MODE_WRITE_ONLY);
        }
        if (!PLAYING_URI.equals(uri)) throw new FileNotFoundException();
        return ParcelFileDescriptor.open(mark(getContext()), ParcelFileDescriptor.MODE_CREATE | ParcelFileDescriptor.MODE_READ_WRITE);
    }

    @Override
    public AssetFileDescriptor openAssetFile(Uri uri, String mode) throws FileNotFoundException {
        if (PLAYING_URI.equals(uri) || SKIN_URI.equals(uri)) return super.openAssetFile(uri, mode);
        if (!"r".equals(mode)) throw new FileNotFoundException("solo se lee");
        return lex(uri);
    }

    @Override
    public String getType(Uri uri) {
        return "application/octet-stream";
    }

    @Override
    public Cursor query(Uri uri, String[] columns, String where, String[] args, String order) {
        String[] all = columns != null ? columns : new String[] {OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE};
        MatrixCursor found = new MatrixCursor(all, 1);
        try (AssetFileDescriptor file = lex(uri)) {
            Object[] row = new Object[all.length];
            for (int i = 0; i < all.length; i++) {
                if (OpenableColumns.DISPLAY_NAME.equals(all[i])) row[i] = LEX;
                if (OpenableColumns.SIZE.equals(all[i])) row[i] = file.getLength();
            }
            found.addRow(row);
        } catch (IOException e) {
            // Otra dirección: no hay nada que contar.
        }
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
