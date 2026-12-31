<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# beonux-preview · coming from another viewer

There is nothing to bring along: Preview opens the same files and changes none.

## Make it the app for your files

Choose it once under Open With in your file manager, or say so in a terminal:

```sh
xdg-mime default org.beonux.Preview.desktop application/pdf image/png image/jpeg image/tiff image/heic image/avif
```

To go back, name the desktop file of the other app in the same way. Nothing is changed in your files.

## What is different

| You are used to | Here |
| :--- | :--- |
| One window with a list of pages or pictures | One file, one window. Alt with the arrows goes to the next page |
| Notes, forms and signatures in a PDF | Not here. Keep the other viewer for them |
| Cutting or turning a photo and saving it | Turning changes only what you see |
| A press on a link that opens the browser at once | The whole address first, and then **Open** |
| Pages of comics, DjVu or EPUB | Not here. PDF, PNG, JPEG, TIFF, HEIC and AVIF only |
| The page where you stopped | Not kept. Preview remembers no file |

## Why somebody would change

The part that reads the file is a second process without files, network or other programs. A damaged PDF can stop that part, and the window says so. The [threat model](THREAT_MODEL.md) says what this does not protect.

## Other viewers

| Project | Choose it for |
| :--- | :--- |
| beonux-preview | Looking at a file from a stranger, pictures and PDF in one app |
| [Papers](https://apps.gnome.org/Papers/) | Notes in a PDF, and other kinds of documents |
| [Loupe](https://apps.gnome.org/Loupe/) | Going through a folder of pictures |
| [Okular](https://apps.kde.org/okular/) | Notes, forms and many kinds of documents |

Nothing here was measured against this app. The other apps were not tried for this page, except where it says so.
