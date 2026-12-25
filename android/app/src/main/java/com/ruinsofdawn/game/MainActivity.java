package com.ruinsofdawn.game;

import org.libsdl.app.SDLActivity;

/** SDL loads libSDL3.so and libmain.so, then calls the Rust SDL_main. */
public class MainActivity extends SDLActivity {
    @Override
    protected String[] getLibraries() {
        return new String[] {"SDL3", "main"};
    }

    /**
     * SDL waits one second for the game and then frees things that the game may still be using: a crash while closing. It also refuses to
     * start twice in one process. The game saves when it leaves the screen, so the process can simply end here and the next start is clean.
     */
    @Override
    protected void onDestroy() {
        Runtime.getRuntime().halt(0);
        super.onDestroy();
    }
}
