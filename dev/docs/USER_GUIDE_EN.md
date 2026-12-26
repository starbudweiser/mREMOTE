# mREMOTE: user guide

mREMOTE shows and drives a Mac from a distance, on your home network or over VPN, with no outside server. It is a modified version of RustDesk 1.5.5 (AGPL-3.0 license).

## Install

You need a Mac with an Apple chip. The package was tried on macOS 15.6.

1. Copy `mREMOTE.zip` to the Mac you want to control (over AirDrop, for instance), unzip it and drag mREMOTE into Applications.
2. Open mREMOTE. macOS warns that the app was downloaded: click "Open".
3. Click "Configure" on the permissions card, then turn mREMOTE on under "Screen & System Audio Recording" and "Accessibility". Quit and reopen when macOS asks.
4. If macOS mentions the "private window picker", click "Allow". The question comes back now and then.
5. Leave mREMOTE open. Without it, this Mac cannot be reached.

## The window

- **This device**: this Mac's addresses (local network and VPN).
- **One-time password**: give it to the person connecting. The arrow makes a new one.
- **When someone controls me**: allow control, clipboard, files, sound.
- **Connection bar**: type an IP address, then "Files", "Terminal" or "Connect".
- **Tabs**: Recent, Favorites, Local network. The "Online" or "Off" status is checked again every 15 seconds.

## Add a device

1. Click "Add".
2. Enter a name and the address shown on the other Mac. To reach it away from home, add its VPN address.
3. Double-click the device.

mREMOTE tries the home address first, then the VPN address. Adding the same address again with an empty field keeps the name and VPN address you had entered.

The "Local network" tab lists the mREMOTE machines found around you, identified by their address.

## First connection

1. A 6-digit code appears on your side and in the left column of the other Mac.
2. If it matches, click "Codes match". If not, close.
3. Type the password shown on the other Mac, or ask the person there to click "Accept".

If a known address answers with a different key, mREMOTE warns you. Continue only if mREMOTE was reinstalled on that machine and the code matches. A network tunnel does not pair: connect normally first.

## Settings

The "Settings" button opens the RustDesk pages: language and theme under General, permanent password under Security (useful for helping on a Mac while its owner is away). mREMOTE starts in French. "Done" takes you back to your devices.

## When it does not work

| Symptom | Check |
| --- | --- |
| Device shows "Off" | mREMOTE is open on the other Mac, the address is right, the VPN is on when you are away |
| Black screen or dead keyboard | Both macOS permissions on the controlled Mac, then relaunch mREMOTE |
| "The secure exchange failed" | Both machines need mREMOTE; an official RustDesk client is refused |
| Empty Local network tab | Both Macs are on the same network; otherwise enter the address with "Add" |

## Current limits

- No Windows, Linux, Android or iOS build yet.
- Screen control has not yet been tried from one Mac to another; encryption and pairing have.
- Away from home you need a VPN.
