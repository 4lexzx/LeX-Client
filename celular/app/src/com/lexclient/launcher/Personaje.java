package com.lexclient.launcher;

import android.annotation.SuppressLint;
import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.opengl.GLES30;
import android.opengl.GLSurfaceView;
import android.opengl.GLUtils;
import android.view.MotionEvent;

import javax.microedition.khronos.egl.EGL10;
import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.egl.EGLDisplay;
import javax.microedition.khronos.opengles.GL10;

/**
 * Tu personaje, vivo, delante del fondo: lo dibuja la tarjeta gráfica (`celular/figura`) con la
 * skin y los cosméticos que llevas en el juego. Se gira con el dedo, y con un toque salta.
 */
@SuppressLint("ViewConstructor")
final class Personaje extends GLSurfaceView implements GLSurfaceView.Renderer {
    /** Sin su biblioteca la portada se queda con el fondo. */
    static final boolean READY = load();

    /** Qué hacer en cuanto se le vea. */
    private final Runnable seen;
    private final float dp;
    private int back, width, height, shown;
    private long last;
    private float x, y;
    private boolean moved;

    Personaje(Context context, Runnable seen) {
        super(context);
        this.seen = seen;
        dp = context.getResources().getDisplayMetrics().density;
        setEGLContextClientVersion(3);
        setEGLConfigChooser(Personaje::choose);
        setRenderer(this);
    }

    private static boolean load() {
        try {
            System.loadLibrary("figura");
            return true;
        } catch (UnsatisfiedLinkError e) {
            return false;
        }
    }

    /** Prepara uno que no sale hasta {@link #estrena}. Sin skin, el de muestra. Tarda. */
    static native boolean prepara(byte[] skin, String ids);

    static native void estrena();

    /** Echa a correr, o se para. */
    static native void corre(boolean on);

    /** Deja libre la memoria que usa. */
    static native void suelta();

    private static native void empieza();

    private static native boolean pinta(int back, int width, int height, float seconds);

    private static native void toca(int what, float x, float y);

    /** Sale el que esté preparado, y se avisa cuando ya se le vea. */
    void swap() {
        queueEvent(() -> {
            estrena();
            shown = 0;
        });
    }

    /** Con los bordes suaves, si se puede. */
    private static EGLConfig choose(EGL10 egl, EGLDisplay display) {
        EGLConfig[] all = new EGLConfig[64];
        int[] found = new int[1], bits = new int[1];
        for (int soft : new int[] {4, 2, 0}) {
            int[] want = {EGL10.EGL_RED_SIZE, 8, EGL10.EGL_GREEN_SIZE, 8, EGL10.EGL_BLUE_SIZE, 8, EGL10.EGL_DEPTH_SIZE, 16,
                    EGL10.EGL_SAMPLE_BUFFERS, soft > 0 ? 1 : 0, EGL10.EGL_SAMPLES, soft, EGL10.EGL_RENDERABLE_TYPE, 0x40, EGL10.EGL_NONE};
            if (!egl.eglChooseConfig(display, want, all, all.length, found)) continue;
            for (int i = 0; i < found[0]; i++) {
                // Puede dar también las de diez bits, que no hacen falta.
                if (egl.eglGetConfigAttrib(display, all[i], EGL10.EGL_RED_SIZE, bits) && bits[0] == 8) return all[i];
            }
        }
        throw new IllegalArgumentException("sin OpenGL ES 3");
    }

    @Override
    public void onSurfaceCreated(GL10 gl, EGLConfig config) {
        back = width = height = shown = 0;
        last = 0;
        empieza();
    }

    @Override
    public void onSurfaceChanged(GL10 gl, int w, int h) {
        if (w == width && h == height && back != 0) return;
        width = w;
        height = h;
        // El mismo fondo que se ve hasta que sale el personaje.
        Bitmap all = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);
        Fondo.paint(new Canvas(all), w, h);
        int[] id = {back};
        if (back == 0) GLES30.glGenTextures(1, id, 0);
        back = id[0];
        GLES30.glBindTexture(GLES30.GL_TEXTURE_2D, back);
        for (int side : new int[] {GLES30.GL_TEXTURE_MIN_FILTER, GLES30.GL_TEXTURE_MAG_FILTER}) GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, side, GLES30.GL_NEAREST);
        for (int side : new int[] {GLES30.GL_TEXTURE_WRAP_S, GLES30.GL_TEXTURE_WRAP_T}) GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, side, GLES30.GL_CLAMP_TO_EDGE);
        GLUtils.texImage2D(GLES30.GL_TEXTURE_2D, 0, all, 0);
        all.recycle();
    }

    @Override
    public void onDrawFrame(GL10 gl) {
        long now = System.nanoTime();
        float seconds = last == 0 ? 0 : Math.min((now - last) / 1e9f, 0.1f);
        last = now;
        // Con la primera ya en la pantalla.
        if (pinta(back, width, height, seconds) && ++shown == 2) post(seen);
    }

    @SuppressLint("ClickableViewAccessibility")
    @Override
    public boolean onTouchEvent(MotionEvent e) {
        switch (e.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
                x = e.getX();
                y = e.getY();
                moved = false;
                toca(0, 0, 0);
                break;
            case MotionEvent.ACTION_MOVE:
                float right = e.getX() - x, down = e.getY() - y;
                if (!moved && Math.hypot(right, down) < 8 * dp) break;
                moved = true;
                toca(2, right / dp, down / dp);
                x += right;
                y += down;
                break;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_CANCEL:
                toca(1, 0, 0);
                if (!moved && e.getActionMasked() == MotionEvent.ACTION_UP) toca(3, 0, 0);
                break;
            default:
        }
        return true;
    }
}
