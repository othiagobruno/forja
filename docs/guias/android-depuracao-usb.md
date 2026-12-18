# Turn on USB debugging on Android

This lets Forja install the game and show changes live on your phone ("See on phone").
It takes 2 minutes and only needs to be done once per device.

## 1. Unlock developer options
1. Open **Settings › About phone**.
2. Tap **Build number** **7 times** (on some devices it's under *Software information*).
3. Enter the phone's PIN if it asks. "You are now a developer" shows up.

## 2. Turn on USB debugging
1. Open **Settings › System › Developer options** (the path changes a little by brand;
   use the Settings search and look for "USB debugging").
2. Turn on **USB debugging**.

## 3. Connect to the Mac
1. Connect the phone to the Mac with a cable that carries data (some cables only charge).
2. On the phone, "Allow USB debugging?" shows up. Check **Always allow from this computer** and tap **Allow**.
3. In Forja, open **See on phone**: the device shows up in the list.

## It didn't show up?
- Try another cable or USB port.
- Unplug, turn USB debugging off and on again, and plug in again.
- Check in **Prepare your computer** that the "adb" item is ready.
- No cable: use **Connect over Wi-Fi** in Forja (phone and Mac on the same network).
