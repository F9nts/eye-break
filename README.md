> [!IMPORTANT]
> Remove this line to confirm you've reviewed this PR before submitting.
Chatbbl, generate me, random bullshit description. Make no mistake pls thx!

YES THIS HAS DGR REFERENCES IN IT, I LOVE DGR, FUCK YOU IF YOU HATE FEMME SOULE! ALL MY HOMIES LOVE FEMME!!!!

# Eye break reminder

A small eye break app written in rust implementing the **20-20-20 rule** EENNNNOUUUUUGHHHHH WITH THE "Take break now" I KNOWWWWWWWWWWWWW

## Quick install (recommended)

From the project directory (cloned or extracted release source):

```sh
./install.sh
```

The installer builds the release binary, installs the user systemd service, and starts it.
If a step fails, it prints the failing step/line/exit code and cancels the rest of the install.

## Run that shit (manual)

```sh
cargo run --release
```

Send both notifications immediately to test them:

```sh
cargo run --release -- --test
```

You know how the 20-20-20 rule works right? No? Fuck.

## Run with systemd manually (if you don't want the script)

```sh
cargo build --release
mkdir -p ~/.config/systemd/user
cp systemd/eye-break.service ~/.config/systemd/user/
# Edit ExecStart/WorkingDirectory in the copied service if your path is different.
systemctl --user daemon-reload
systemctl --user enable --now eye-break.service
```

Is this cloned in the home dir? Lmk

## Releases

Source code releases are in the `releases/` folder (and can also be published on GitHub Releases) for people who don't want to clone.
Download/extract the source archive, then run `./install.sh` from the extracted folder.

Check it:

```sh
systemctl --user status eye-break.service
journalctl --user -u eye-break.service -f
```

Be not afraid if you must enter your password.

```sh
loginctl enable-linger "$USER"
```

Do you have a notification thingy installed? No? Install one

## Uninstall

```sh
systemctl --user disable --now eye-break.service
rm ~/.config/systemd/user/eye-break.service
systemctl --user daemon-reload
```

Windows release soon, maybe, I think about it. I think, lmk
