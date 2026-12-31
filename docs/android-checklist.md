# Android: real-device checklist

The Android app (`android/app`, the phone library `android/rust/zikaron-mobile`) is built on a Mac or Linux host for one
ABI (`arm64-v8a`) and checked on the emulator. Neither the host tests nor the emulator run a real phone's installer, its
vendor's battery and storage rules, a low-memory device, a real camera or a real fingerprint sensor. This list is for a
person with an arm64 phone on Android 11 or later: each item says what to do and what must be seen. An item that does not
hold is a finding; write down the item number, the phone model and Android version, what was seen and the exact words on
screen.

Use a phone without Zikaron installed for items 1 to 4, and a test-mode or local chain for every item that sends.

## Build

0. With JDK 17, the Android SDK (platform 35, build-tools 35.0.1), NDK r27c and the Rust target `aarch64-linux-android`
   installed, in a clone of this repository with `JAVA_HOME`, `ANDROID_HOME` and `ANDROID_NDK_HOME` set:
   `cd android && ./gradlew --no-daemon assembleDebug bindingsCheck` finishes without errors.

## Installing

1. **Sideload**: copy the APK to the phone and open it from a file manager. The system asks to allow installs from that
   source; once allowed, the app installs. On a managed device, note each screen of the first-install flow (developer
   mode, the waiting day, the biometric or screen-lock confirmation) and whether it asked only once.
2. **Certificate**: on the host, `apksigner verify --print-certs <apk>` prints the certificate SHA-256 the release page
   gives, and `sha256sum <apk>` the file hash `SHA256SUMS.txt` gives.
3. **The other signature**: with a release-signed Zikaron installed, installing a debug-signed one is refused, and the
   words of the refusal name the signature. Note them.
4. **Upgrade**: installing a newer release-signed APK over an older one keeps the ledger, the identities and the
   originals kept in the app: open a record and view its photo.

## Recording

5. **One photo**: on Home press **Photo record**, take a photo, press **Add to ledger**. Open the record and press **Save
   original**; copy the saved file to a computer by cable. `sha256sum` of it is the content fingerprint shown under the
   record's details.
6. **From the album**: choose from the album a photo taken with location on. Copy the same photo from the phone to a
   computer by cable and compare the two hashes. They may differ, because the system can remove the location from the
   copy it hands to an app; write down the phone and which it was.
7. **Ten in a row**: take ten photos without leaving the camera and add them; put them all on chain in one go. Take one
   more, and as soon as it is taken stop the app from the recent apps list: opened again, the ledger holds either that
   photo with its original or nothing of it.
8. **A large file**: record a video of more than 500 MB. The app stays usable while it is kept, and the original saves
   out whole.
9. **Storage full**: with the phone's storage nearly full, take a photo. The app says the original was not kept, and the
   ledger has no entry for it.
10. **Shared in**: from the gallery and from a file manager, share one file and then several to Zikaron. Each arrives on
    the recording page; a shared record package or grant opens on its check instead.

## Files

11. **Read in**: pick a file for each of: a record package, a grant file, terms, a whole-machine backup to view and to
    restore, a key file, a handoff file and a ledger folder. Each is taken, including one with a Chinese name.
12. **Save to**: export a whole-machine backup and save it to a folder you choose; the file is there. Export again and
    cancel the save: the app says the backup was not saved, and Settings > Local data does not show it as the last
    backup. Do the same with a key file: cancelled, the identity is not marked backed up.
13. **Folders**: export a ledger mirror to a folder, and take the originals out of a record package into a folder. The
    files and subfolders are there. Taking the originals out again into the same folder writes nothing and says so.
14. **Share**: share a record package, a grant package and a picture of a code; another app receives each whole.

## Notifications

15. **Refused**: turn on Settings > Notifications > Background watch and refuse the permission. The switch stays off and
    the app offers the system settings.
16. **Background watch, locked**: allow notifications, turn the watch on, lock the phone, and have the issuer revoke a
    grant you hold. Within about fifteen minutes one notification comes, with the record's name as its title and no
    address or number in it. Tapping it asks for the passcode and then opens that grant.
17. **Background watch, restarted**: with the watch on, restart the phone and do not open the app. A grant about to
    expire is still told.
18. **Background watch, off**: turn the watch off. No further notification comes, and Settings > Apps > Zikaron shows no
    pending background work.
19. **Battery saving**: with battery saving on, the round may come later than fifteen minutes; note how late.

## Life cycle

20. **Lock by idle time**: set the idle time to one minute, leave the app for two minutes, and come back. The lock screen
    is shown. Typing counts as use: type into a long field for ninety seconds; the app does not lock.
21. **Killed**: with the app in the background, have the system stop it. Opening it again asks for the passcode and keeps
    everything that had landed.
22. **Turned**: hold the phone sideways on each main page. The pages stay upright and nothing typed is lost.

## Low-memory unlock and fingerprint

23. **Time**: on a phone with 3 GB of memory or less, unlock with the passcode. Note the time from the last character to
    the home page, and whether the app was ever stopped by the system while unlocking.
24. **Fingerprint**: turn on fingerprint unlock (Settings > Security) and unlock with it. Then add a new fingerprint in
    the system settings: the next unlock says fingerprint unlock was turned off and takes the passcode. Change the
    passcode, restore a backup and reset: each turns fingerprint unlock off. Showing the recovery phrase still asks for
    the passcode itself.

## Platform

25. **Not checked elsewhere**: note whether the app keeps the right time zone after the phone's zone changes, whether the
    phone uses 16 KB pages, whether a system proxy set in the Wi-Fi settings is followed (Settings > Network > Proxy),
    and that the system's cloud backup lists no Zikaron data. The app's permissions are network, network state, camera,
    notifications, fingerprint, running at startup and installing unknown apps, and nothing else.
26. **Other screens and hands**: with the largest font, with dark mode, and with the screen reader on, walk recording,
    putting on chain and showing a code. No text is cut and every key has a name.

## Update

27. **In-app update**: with a newer release on the release page, Settings > About shows it and offers to download it; the
    progress shows, then the checksum and the on-chain record are checked and the app offers to install it. With
    installing unknown apps not allowed, it first asks to allow it in the system settings; allow it, come back, and the
    system's install dialog opens. Turn the network off while downloading: the row says the download was interrupted and
    offers it again. Cancel the system's dialog: About says it was not installed and the package is kept.

## Scanning

28. **Scan**: from Home press the scan key; the system asks for the camera once. Scan each of these from another phone's
    screen and from a computer's: a record code, a grant code, a grant code of a grant passed on once, an address, and a
    web address of a record package. Each opens what it names; a web address is shown first and fetched only once you
    agree. For any that does not scan, note the phone, and how large the code was on the other screen. Turn the
    flashlight on and off.
29. **Refused**: on a fresh install refuse the camera. The page says there is no camera access and offers the system
    settings and photos; pressing scan again does not ask again.
30. **From photos**: choose a picture of a code from photos; it opens as if scanned. No storage permission was asked for.

## Keys and ledger

31. **Key change**: change the key to the end, once locking the phone in the middle and once turning the network off in
    the middle. It goes on from where it stood each time, and the next record is signed by the new key.
32. **New root**: move an identity to a new root to the end; both sides then read that they point at each other.
33. **Backup both ways**: restore a backup from the phone on a computer, and one from a computer on the phone.
34. **Hand-over**: hand the ledger from the phone to a computer, write one entry there, and take it back on the phone.
    In between, the phone writes nothing.
