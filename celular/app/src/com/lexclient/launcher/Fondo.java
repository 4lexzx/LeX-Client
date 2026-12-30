package com.lexclient.launcher;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.RadialGradient;
import android.graphics.Shader;
import android.view.View;

/** El fondo de la portada, que se ve solo hasta que sale el personaje: noche, un resplandor detrás del personaje y colinas de bloques. */
final class Fondo extends View {
    Fondo(Context context) {
        super(context);
    }

    /** Un número entre 0 y 1 que siempre es el mismo para esa casilla. */
    private static float at(int x, int y) {
        int n = x * 374761393 + y * 668265263;
        n = (n ^ (n >>> 13)) * 1274126177;
        return ((n ^ (n >>> 16)) & 0xFFFF) / 65535f;
    }

    @Override
    protected void onDraw(Canvas canvas) {
        paint(canvas, getWidth(), getHeight());
    }

    static void paint(Canvas canvas, int w, int h) {
        Paint sky = new Paint(), glow = new Paint(), block = new Paint(), star = new Paint();
        sky.setShader(new LinearGradient(0, 0, w * 0.35f, h, 0xFF0B0E15, 0xFF16203A, Shader.TileMode.CLAMP));
        glow.setShader(new RadialGradient(w * 0.73f, h * 0.5f, h * 0.85f, new int[] {0x664AA8FF, 0x223F7FE0, 0}, new float[] {0, 0.45f, 1}, Shader.TileMode.CLAMP));
        canvas.drawRect(0, 0, w, h, sky);
        float side = h / 26f;
        for (int i = 0; i < 46; i++) {
            float x = at(i, 1) * w, y = at(i, 2) * h * 0.62f, r = side * (0.05f + 0.05f * at(i, 3));
            star.setColor(((int) (40 + 130 * at(i, 4)) << 24) | 0xCFE6FF);
            canvas.drawRect(x - r, y - r, x + r, y + r, star);
        }
        canvas.drawRect(0, 0, w, h, glow);
        // Tres filas de colinas, de lejos a cerca.
        int[] tones = {0x0E1830, 0x0C1326, 0x090E1A};
        for (int row = 0; row < 3; row++) {
            for (int x = 0; x * side < w; x++) {
                double wave = Math.sin(x * (0.19 + row * 0.05) + row * 2.1) * 1.7 + Math.sin(x * 0.43 + row) * 0.9;
                int tall = (int) Math.round(5.2 - row * 1.35 + wave);
                for (int y = 0; y < tall; y++) {
                    int shade = (int) (at(x + row * 97, y) * 7) + (y == tall - 1 ? 9 : 0);
                    int c = tones[row];
                    block.setColor(0xFF000000 | Math.min(255, ((c >> 16) & 255) + shade) << 16 | Math.min(255, ((c >> 8) & 255) + shade) << 8 | Math.min(255, (c & 255) + shade * 2));
                    canvas.drawRect(x * side, h - (y + 1) * side, (x + 1) * side + 1, h - y * side + 1, block);
                }
            }
        }
    }
}
