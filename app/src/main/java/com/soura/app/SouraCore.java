package com.soura.app;

/** JNI bridge to the Rust core (core/src/lib.rs). */
public final class SouraCore {
    static {
        System.loadLibrary("soura_core");
    }

    private SouraCore() {}

    public static native int surahCount();

    public static native String surahName(int index);

    public static native int surahAyahs(int index);

    public static native int totalAyahs();
}
