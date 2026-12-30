package com.lexclient.launcher;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.function.Consumer;

/**
 * Una app que LeX trae de su página oficial. Si se corta sigue por donde iba, y solo se da por
 * buena si es la auténtica: la misma, byte a byte, que publicaron sus autores.
 */
final class Descarga {
    /** Cómo se llama mientras le falta algo. */
    private static final String PART = ".parte";
    private static final int PAGE = 1 << 16;

    /** Algo que ha ido mal y se puede contar tal cual. */
    private static final class Bad extends IOException {
        Bad(String why) {
            super(why);
        }
    }

    final String name;
    private final String from, print;
    private final long bytes;
    private volatile int done = -1;

    Descarga(String name, String from, long bytes, String print) {
        this.name = name;
        this.from = from;
        this.bytes = bytes;
        this.print = print;
    }

    /** Cuánto lleva, de 0 a 100, o -1 si no se está descargando. */
    int done() {
        return done;
    }

    String size() {
        return Math.max(1, Math.round(bytes / 1e6)) + " MB";
    }

    /** Si ya está en esa carpeta: solo llega a llamarse así cuando se ha comprobado. */
    boolean ready(File folder) {
        return new File(folder, name).length() == bytes;
    }

    /** Borra lo descargado, que ya no hace falta. */
    static void forget(File folder, String name) {
        new File(folder, name).delete();
        new File(folder, name + PART).delete();
    }

    /** Sin esperar. Al acabar dice lo que ha ido mal, o nada si ya está. */
    void start(File folder, Consumer<String> end) {
        if (done >= 0) return;
        done = 0;
        new Thread(() -> {
            String bad = null;
            try {
                bring(folder);
            } catch (Bad e) {
                bad = e.getMessage();
            } catch (IOException e) {
                bad = String.valueOf(e.getMessage()).contains("ENOSPC") ? "No queda espacio en el celular" : "No hay conexión a internet";
            }
            done = -1;
            end.accept(bad);
        }, "lex-descarga").start();
    }

    void bring(File folder) throws IOException {
        File whole = new File(folder, name), part = new File(folder, name + PART);
        while (part.length() < bytes) {
            long had = part.length();
            try {
                more(part);
            } catch (IOException e) {
                // Si ha llegado algo, se sigue por ahí. Si no, no hay nada que hacer.
                if (part.length() <= had) throw e;
            }
        }
        if (part.length() != bytes || !print.equals(print(part))) {
            part.delete();
            throw new Bad("El archivo ha llegado mal");
        }
        if (!part.renameTo(whole)) throw new Bad("No se puede guardar en el celular");
    }

    /** Lo que quede, hasta que se corte. */
    private void more(File part) throws IOException {
        long had = part.length();
        HttpURLConnection link = open(from);
        if (had > 0) link.setRequestProperty("Range", "bytes=" + had + "-");
        try {
            int answer = link.getResponseCode();
            if (answer != HttpURLConnection.HTTP_OK && answer != HttpURLConnection.HTTP_PARTIAL) throw new Bad("La página responde " + answer);
            // Si no sabe seguir, lo manda otra vez entero.
            boolean on = answer == HttpURLConnection.HTTP_PARTIAL;
            long now = on ? had : 0;
            try (InputStream in = link.getInputStream(); FileOutputStream out = new FileOutputStream(part, on)) {
                byte[] page = new byte[PAGE];
                for (int n; now < bytes && (n = in.read(page)) >= 0; ) {
                    out.write(page, 0, n);
                    now += n;
                    done = (int) Math.min(100, now * 100 / bytes);
                }
            }
            if (now < bytes && now <= had) throw new IOException("La descarga se ha cortado");
        } finally {
            link.disconnect();
        }
    }

    private static HttpURLConnection open(String from) throws IOException {
        HttpURLConnection link = (HttpURLConnection) new URL(from).openConnection();
        link.setConnectTimeout(15_000);
        link.setReadTimeout(20_000);
        // Sin decir qué celular es.
        link.setRequestProperty("User-Agent", "LeX");
        link.setRequestProperty("Cache-Control", "no-cache");
        return link;
    }

    /** Un texto corto. */
    static String text(String from) throws IOException {
        HttpURLConnection link = open(from);
        try {
            if (link.getResponseCode() != HttpURLConnection.HTTP_OK) throw new IOException("La página responde " + link.getResponseCode());
            ByteArrayOutputStream all = new ByteArrayOutputStream();
            try (InputStream in = link.getInputStream()) {
                byte[] page = new byte[PAGE];
                for (int n; all.size() < PAGE && (n = in.read(page)) >= 0; ) all.write(page, 0, n);
            }
            return new String(all.toByteArray(), StandardCharsets.UTF_8);
        } finally {
            link.disconnect();
        }
    }

    /** La huella de un archivo: SHA-256. */
    private static String print(File file) throws IOException {
        try (InputStream in = new FileInputStream(file)) {
            MessageDigest sum = MessageDigest.getInstance("SHA-256");
            byte[] page = new byte[PAGE];
            for (int n; (n = in.read(page)) >= 0; ) sum.update(page, 0, n);
            StringBuilder hex = new StringBuilder();
            for (byte b : sum.digest()) hex.append(Character.forDigit(b >> 4 & 15, 16)).append(Character.forDigit(b & 15, 16));
            return hex.toString();
        } catch (NoSuchAlgorithmException e) {
            throw new IOException(e);
        }
    }
}
