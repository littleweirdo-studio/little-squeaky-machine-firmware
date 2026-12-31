# Wi-Fi browser page

The Wi-Fi app shows the machine's IP address on the **STATUS** screen. Open
that address in a browser on the same network.

Use the page only on a trusted network. It has no authentication and uses
unencrypted HTTP. Anyone on the network can replace apps and download or
replace the soundbank and saved patches.

The page provides three groups of actions:

- Install applications
- Back up or restore the soundbank
- Review, download, and upload patches

## Install an app

1. Select a destination slot under **Destination slot**.
2. Choose a compatible `.bin` application image. Do not select an ELF file.
3. Select **Upload application** and confirm the replacement.
4. Wait for **Upload complete**. Do not power off the machine during the upload.

Uploading replaces the selected app slot. The running Wi-Fi app cannot be
overwritten. After an app is installed, use **APP LAUNCHER** to return to the
launcher and select the new app.

## Back up the soundbank

Select **Download backup** to save the complete 8 MiB soundbank as
`soundbank.bin`. Keep this file before installing apps or changing patches.

## Restore the soundbank

1. Choose a `.bin` soundbank image exactly 8 MiB in size.
2. Select **Restore soundbank**.
3. Confirm that the restore replaces all saved patches.
4. Wait for **Soundbank upload complete**. Do not power off the machine.

Restoring replaces every saved patch. An interrupted upload or restore can leave
the soundbank damaged or unusable.

## Review and download patches

Open **Patches**, **Waveforms**, and **Samples** under **Soundbank contents**
to review the current soundbank.

Select a patch name to download its JSON file. Waveform previews load as you
scroll.

Waveform names are not stored in every soundbank, and sample names are not stored
on the device. When names are unavailable, the page shows bank and slot numbers.

## Upload a patch

1. Download a soundbank backup first.
2. Under **Soundbank contents**, choose **Patch JSON**.
3. Select a JSON patch file no larger than 16 KiB.
4. Select **Upload to next empty slot** and confirm.
5. Wait for the upload to finish. Do not power off the machine.

The page writes the patch to the next empty patch slot. If all 200 patch slots
are full, patch upload is unavailable until you restore a soundbank with
available slots.

An interrupted or failed patch upload can affect the soundbank. Restore the
backup if the soundbank contents are no longer correct.
