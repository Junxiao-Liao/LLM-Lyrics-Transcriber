# Install

Go to the [latest release](https://github.com/Junxiao-Liao/LLM-Lyrics-Transcriber/releases/latest) and download one file for your computer.

!!! note "Do you have version 0.0.1-alpha.6 or older?"

    Read [Move from an older version](#move-from-an-older-version) first. The update button in those versions cannot bring you to the new one.

## Choose your download

=== "Windows"

    Download the file ending in `windows-x64-setup.exe` and open it. It installs for your user account only.

    The app is not signed yet, so Windows may show **Windows protected your PC**. If you downloaded it from the release page above, choose **More info**, then **Run anyway**.

=== "macOS"

    Download the file ending in `macos-arm64.dmg`. It works on Macs with Apple silicon (M1 or later). There is no download for Intel Macs.

    1. Open the file and drag the app to **Applications**.
    2. Open the app. It is not signed yet, so macOS blocks it the first time.
    3. Open **System Settings**, then **Privacy & Security**. Scroll down and choose **Open Anyway**.

    Does macOS say the app is damaged? See [Troubleshooting](troubleshooting.md#macos-says-the-app-is-damaged).

=== "Linux"

    - **Ubuntu and Debian:** download the file ending in `linux-x64.deb` and open it with your software installer.
    - **Other systems:** download the file ending in `linux-x64.AppImage`. In your file manager, open its properties, allow it to run as a program, then open it.

    The downloads are built on Ubuntu 22.04. Older systems may not run them.

## Use it without installing

Each system also has a download with `portable` in its name. Unpack it and open the program inside. Settings and keys are kept in a `data` folder next to the program, so you can move the whole folder to another place.

Keep the small file named `portable`. It tells the app to work this way.

## Move from an older version

The program was renamed from Lyrics Generator after version 0.0.1-alpha.6, so you need to download it by hand once. Later updates come through the app again.

1. Close the old app.
2. Download and install the new one as described above.
3. Open it and check that your settings and API key are there.
4. Uninstall **Lyrics Generator** the way you remove any other app. If the uninstaller offers to delete application data, say no: both apps use the same data.

**Portable version:** unpack the new download, then copy the whole `data` folder from the old folder into the new one, next to the program. Then delete the old folder.

Your export choices are reset once, to the [new, safer defaults](export.md).

## Updates

The app looks for a new version when it starts. You can turn this off, or check yourself, in **Settings**.

- **Portable and AppImage:** the app downloads the update, checks it, and puts it in place when it restarts.
- **Installed on Windows, macOS or Linux:** the app downloads and checks the new installer, then opens it for you.

Next: [set up a model](set-up-a-model.md).
