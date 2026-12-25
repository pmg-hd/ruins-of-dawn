package com.ruinsofdawn.game;

import org.libsdl.app.SDLActivity;

/** SDL loads libSDL3.so and libmain.so, then calls the Rust SDL_main. */
public class MainActivity extends SDLActivity {
    @Override
    protected String[] getLibraries() {
        return new String[] {"SDL3", "main"};
    }
}
