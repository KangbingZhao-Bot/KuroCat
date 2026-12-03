## Desktop visibility CLI

Build this version and start the desktop app. On macOS, use the executable
inside the app bundle, for example:

```sh
/Applications/KuroCat.app/Contents/MacOS/KuroCat hide
/Applications/KuroCat.app/Contents/MacOS/KuroCat show
```

On Linux, run `KuroCat hide` or `KuroCat show` using the executable from
this build. Both commands target the running instance for the current user.
Repeated requests keep the window in the requested state. If the instance
is unavailable or fails to accept the request, the command reports an error
and exits with status 1.

The commands affect only the main desktop window. The tray or menu bar item
and the OBS and Live Capture settings remain available. Show also leaves
the input-hook pause setting intact. A subsequent action in the desktop app
can change visibility again.

The CLI uses a Unix socket in a private subdirectory of KuroCat's app data
directory. Both processes need the same home directory. Windows and Android
do not provide this CLI.
