# Pupitre help

Pupitre is a tabbed terminal designed to be fully usable with the keyboard and with the Orca
screen reader. It works on X11 and Wayland (XFCE, GNOME, KDE, Sway…).

This help describes everything Pupitre can do. Features marked **(coming)** are planned but
not available yet.

## Contents

To get started: "First steps", "How do I…?" and "Short glossary", right after these
contents.

Then the details of each feature:

1. Starting

2. Keyboard shortcuts

3. Tabs and windows

4. Moving around with the keyboard and Orca

5. Copy, paste, search

6. Text size and full screen

7. Pupitre messages

8. SSH connections, passphrases and keyring

9. Shells and prompt

10. End of commands and moving between commands

11. Configuration: `pupitre.toml`

12. Themes and colors

13. Fonts

14. Command-line commands

15. If something goes wrong

16. Privacy

17. Files used by Pupitre

18. Planned for later

---

## First steps

This part is for you if you have never, or hardly ever, used a terminal. Read it in order; it
takes about ten minutes, with Pupitre open next to it so you can try things as you go.
If a word stops you, it is explained in the "Short glossary", further down.

### What is a terminal?

A terminal is a window where you give orders to the computer by typing them, instead of
clicking buttons. Each order is called a **command**: you type it, you press **Enter**, the
computer runs it and writes its answer underneath.

The program that understands your commands is called the **shell** (bash, zsh, fish…). Pupitre
is the window that shows it: it handles the tabs, the text, the colors, and makes everything
readable by Orca.

Nothing you type is run before you press Enter. Until you press it, you can correct with
Backspace, or erase everything with Ctrl+U.

### The Pupitre window

Diagram of the window (its text description follows):

```
[ tab 1 ] [ tab 2 ] [ + ]                           [ flag ] [ Menu ]
  (message bar, only when Pupitre has something to say)
  (search bar, only after Ctrl+Shift+F)

  user@machine ~ λ  _
  ^ the prompt     ^ the cursor: what you type is written here
```

From top to bottom:

1. **The tab bar.** Each tab is an independent terminal, like the tabs of a web browser. Just
   after the last tab, the **+** button opens a new one. On the right, a flag shows your
   keyboard layout, then the **Menu** button gives access to every feature.

2. **The message bar**, which only appears when Pupitre tells you something (a configuration
   error, for example). Orca reads it as soon as it appears.

3. **The search bar**, which only appears when you search for some text.

4. **The terminal**, which takes up the rest. The bottom line starts with the **prompt**: it
   shows that the shell is waiting for your command. With Pupitre's prompt, it ends with the
   **λ** sign.

### Your first command

Try these, pressing Enter after each line:

| Command | What it does |
|---|---|
| `pwd` | shows the folder you are in (at first, your home folder) |
| `ls` | lists the files and folders in this folder |
| `cd Documents` | goes into the Documents folder |
| `cd ..` | goes up one folder |
| `cd` | goes back to your home folder |
| `clear` | clears the screen (nothing is lost, it is just easier to read) |
| `exit` | closes the tab |

To read the manual of a command: `man ls` (key **q** to quit), or `ls --help`.

### The five things to know

1. **Up arrow ↑**: brings back the previous command, to run it again or correct it. Down
   arrow ↓ goes back down.

2. **Tab**: completes the name of a file or a command. Type `cd Doc` then Tab: the shell
   writes `cd Documents/` for you.

3. **Ctrl+C**: stops the running command (a command that does not finish, for example).
   **Careful**: in a terminal, Ctrl+C is **not** "copy".

4. **Ctrl+Shift+C** and **Ctrl+Shift+V**: copy and paste. They are the usual ones, with Shift
   added, because Ctrl+C is already taken by the previous item.

5. **q**: quits most programs that show text page by page (`man`, `less`, `git log`…).

### Guided tour of Pupitre

Do each step once: you will know the essentials.

1. **Open a second tab**: Ctrl+Shift+T. A new tab opens and becomes the active tab.

2. **Switch from one tab to another**: Ctrl+Page Up and Ctrl+Page Down. Or Alt+1 for the
   first tab, Alt+2 for the second, and so on. Orca reads the name of the tab.

3. **Give the tab a name**: double-click its name, or Menu ▸ "Rename tab". Type for example
   "Tests", then Enter.

4. **Make the text larger**: Ctrl+plus, several times if needed. Ctrl+0 goes back to the
   normal size.

5. **Find a word already shown**: type `ls`, Enter, then Ctrl+Shift+F and type the name of a
   file you can see. Esc closes the search.

6. **Reach the menu without a mouse**: Ctrl+Tab moves the keyboard out of the terminal and
   goes from one part of the window to the next. Keep going until "Menu", then Enter. The
   arrows move through the menu, Esc closes it.

7. **Change a setting**: Menu ▸ "Settings…". Choose for example another color theme. The
   change applies and is saved right away. Esc closes the window.

8. **Open this help**: Ctrl+Shift+H, at any time. The "Search the help" field finds a section
   from a word.

9. **Close the tab**: Ctrl+Shift+W, `exit`, or the tab's "×" button. If a command is still
   running, Pupitre asks for confirmation, and the answer offered by default is "Cancel": you
   cannot lose anything by mistake.

The keyboard tour with Ctrl+Tab (Ctrl+Shift+Tab the other way round):

```
terminal → messages → search → tabs → + → Menu → terminal
```

The messages and the search are only part of the tour when they are shown. On the tab bar,
the left and right arrows change tabs.

### What you do not risk

- Closing Pupitre or a tab does not delete any file.

- Pupitre never changes your configuration files (`.bashrc` and the others).

- Pasted text does not run on its own, in the shells that allow this (bash, zsh, fish…): you
  stay in control until Enter (section 5).

- If the window closes suddenly, your commands keep running: start Pupitre again, it finds
  your tabs (section 15).

Real caution is about the commands themselves: `rm` deletes files without going through the
trash, and a command preceded by `sudo` acts with full rights on the system. Pupitre shows
the latter with the "⚠ ROOT" mark on the tab (section 3).

## How do I…?

The most common questions, with the short answer and the section that gives the details.
The "Search the help" field also finds a question from a word.

### Typing and reading

- **Correct a command I already ran?** Up arrow ↑ to bring it back, correct it, Enter.

- **Stop a command that does not finish?** Ctrl+C. If it resists, close the tab
  (Ctrl+Shift+W).

- **Get out of a program that takes up the whole window?** Try in this order: q, Esc,
  Ctrl+C. For the `vim` editor: Esc, then `:q!` and Enter. For `nano`: Ctrl+X.

- **Know when a long command has finished?** Orca announces it when it took 5 seconds or
  more, with its success or failure (section 10).

- **Read again a past command and its answer?** Ctrl+Shift+↑ and Ctrl+Shift+↓ jump from
  command to command, and Orca reads each one (section 10).

- **Scroll back up in the text?** Shift+Page Up and Shift+Page Down, or the mouse wheel.

- **Clear the screen?** `clear`, or Ctrl+L.

### Tabs and windows

- **Open a tab?** Ctrl+Shift+T, or the + button. A new window: Ctrl+Shift+N.

- **Change tabs?** Ctrl+Page Down, Ctrl+Page Up, or Alt+1 to Alt+9.

- **Rename a tab?** Double-click its name, or Menu ▸ "Rename tab".

- **Move a tab to another window?** Right-click the tab ▸ "Move to a new window" (section 3).

- **Understand the symbol on a tab?** ✓ command succeeded, ✗ command failed, ● bell or
  notification, ⇄ connection to a server, ⚠ ROOT full rights, ✦ AI assistant
  (sections 3 and 7).

### Copy, paste, find

- **Copy?** Select the text, then Ctrl+Shift+C. Text selected with the mouse is already
  copied anyway (section 5).

- **Paste?** Ctrl+Shift+V, or right-click in the terminal ▸ "Paste".

- **Open the terminal menu (Cut, Copy, Paste, Search) with the keyboard?** Shift+F10, or the
  Menu key of the keyboard.

- **Open a web address shown on screen?** Ctrl+click it.

- **Find a word shown further up?** Ctrl+Shift+F, then Enter to go up from one match to the
  next (section 5).

- **Find a command typed long ago?** Ctrl+R in the shell, then type part of the command;
  Enter runs it again, Esc gives up.

### See better, hear better

- **Make the text larger?** Ctrl+plus; smaller Ctrl+minus; normal Ctrl+0 (section 6).

- **Change colors, or switch to high contrast?** Menu ▸ "Settings…" ▸ theme "High contrast
  dark" or "High contrast light" (section 12).

- **Change the font?** Menu ▸ "Settings…" ▸ "Font" (section 13).

- **Use the whole screen?** F11, and F11 again to leave.

- **Silence the end-of-command announcements?** Setting `annonce_fin_commande = "aucune"`
  (section 10).

- **Know which keyboard layout is active?** The flag on the right of the tab bar; every
  change is announced (section 4).

### Servers and passwords

- **Connect to a server?** Ctrl+Shift+O opens "SSH connections": choose the server, or
  "Add…" to describe a new one (section 8).

- **Stop typing my passphrase every time?** Tick "Save in the keyring" when Pupitre asks for
  it (section 8).

- **Know whether I am on my machine or on a server?** The tab shows ⇄ followed by the server,
  and Orca says it (section 3).

### Setting up Pupitre

- **Change a setting?** Menu ▸ "Settings…" for the most common ones; Menu ▸ "Edit the
  configuration…" for all the others (section 11).

- **Change a shortcut?** The `[raccourcis]` section of the configuration (section 2).

- **Use another shell?** Menu ▸ "New tab with" for once, or the `shell` setting for always
  (section 9).

- **Go back to the original settings?** Delete the setting's line in `pupitre.toml`: the
  default value comes back (section 11).

### When something is wrong

- **A message talks about a configuration error?** It shows the faulty line; Pupitre goes on
  with the previous settings. Correct the line and save (section 11).

- **The tab says "The shell has exited"?** Press Enter to open a new one (section 3).

- **Pupitre closed on its own?** Start it again: it reopens your tabs (section 15).

- **A command says "Permission denied"?** Your account is not allowed to do this. Only put
  `sudo` in front if you know what the command does.

- **A command says "command not found"?** Check the spelling; otherwise the program is not
  installed.

## Short glossary

- **SSH agent**: a program that keeps your SSH keys unlocked during the session, so that the
  passphrase is not asked for at each connection. Pupitre always provides one.

- **Command**: a written order, confirmed with Enter. Examples: `ls`, `cd Documents`.

- **Configuration**: your settings, stored in the file `~/.config/pupitre/pupitre.toml`.

- **Cursor**: the block that shows where what you type is written.

- **Keyboard layout**: how keys map to letters (QWERTY, AZERTY, Dvorak…).

- **Current folder**: the folder "where you are"; `pwd` shows it, `cd` changes it.

- **Home folder**: your own folder, written `~` (for example `~/Documents`).

- **History**: two meanings. The **shell** history is the list of commands already typed
  (up arrow, Ctrl+R). The **terminal** history is the text already shown, which you can
  scroll through and where Ctrl+Shift+F searches.

- **Prompt**: the start of the line where you type; it shows that the shell is waiting for a
  command, and often recalls the user, the machine and the current folder.

- **Tab**: one terminal among others in the same window.

- **Orca**: the screen reader of the Linux desktop, which reads aloud or in braille.

- **Passphrase**: the password that protects an SSH key.

- **Full-screen program**: a program that takes up the whole terminal and is driven with its
  own keys (`vim`, `less`, `htop`, `mc`…).

- **Shortcut**: a key combination that triggers an action, such as Ctrl+Shift+T.

- **Root**: the account that has every right on the machine. `sudo` runs a command as root.

- **Server**: another computer, often remote, that you connect to.

- **Shell**: the program that reads your commands and runs them (bash, zsh, fish, nushell…).

- **SSH**: the secure way to connect to the terminal of another computer.

- **Starship**: the program that draws Pupitre's prompt (section 9).

- **Terminal**: the window where you type commands. Pupitre is one.

- **Theme**: the set of colors of the terminal.

- **Keyring**: your desktop's password safe (GNOME Keyring, KWallet…).

---

## 1. Starting

- Start Pupitre from the applications menu ("System" category), or type `pupitre` in a
  terminal.

- If Pupitre is already open, starting it again simply opens a new window.

- When it opens, the window takes half the width of the screen. You can then resize it
  freely.

- The first time it starts, Pupitre creates its commented configuration file:
  `~/.config/pupitre/pupitre.toml`.

## 2. Keyboard shortcuts

Pupitre uses Ctrl+Shift for its own shortcuts. Ctrl alone stays with the programs: Ctrl+C
interrupts a command, Ctrl+W deletes a word, and so on. No shortcut conflicts with Orca's.

| Action | Shortcut |
|---|---|
| New tab | Ctrl+Shift+T |
| Close tab | Ctrl+Shift+W |
| New window | Ctrl+Shift+N |
| SSH connections | Ctrl+Shift+O |
| Copy | Ctrl+Shift+C |
| Paste | Ctrl+Shift+V |
| Search the history | Ctrl+Shift+F |
| Next tab | Ctrl+Page Down |
| Previous tab | Ctrl+Page Up |
| Go to tab 1 to 9 | Alt+1 … Alt+9 |
| Larger text | Ctrl+plus |
| Smaller text | Ctrl+minus |
| Normal size | Ctrl+0 |
| Full screen | F11 |
| Leave the terminal to the next element | Ctrl+Tab |
| Back to the previous element | Ctrl+Shift+Tab |
| Previous command | Ctrl+Shift+↑ |
| Next command | Ctrl+Shift+↓ |
| Open this help | Ctrl+Shift+H |

Shortcuts follow the letter of your keyboard layout: Ctrl+Shift+T works wherever the letter T
is, in QWERTY, AZERTY or Dvorak. For Alt+1…9 and Ctrl+0, the position of the key is what
counts: the row of digits, even if it produces other characters without Shift. On layouts
where "+" needs Shift, Ctrl+Shift+plus works too.

Keys deliberately left to the programs:
- **Tab** stays with the shell (completion);

- **F1** and **F10** stay with the programs (help and quit in mc, htop…);

- **Ctrl+letter** stays with the programs.

### Changing a shortcut

The table above gives the default shortcuts. To change one, open the configuration (menu ▸
"Edit the configuration…"), remove the `#` from the line you want in the `[raccourcis]`
section, then write the new combination:

```toml
[raccourcis]
nouvel_onglet = "Ctrl+Shift+J"
plein_ecran = "F9"
aide = ""
```

- **How to write it**: the modifiers `Ctrl`, `Shift`, `Alt` and `Super`, joined by `+`, then
  the key; case and order do not matter (`"shift+ctrl+t"` means `"Ctrl+Shift+T"`). Key names
  are those of this table: `plus`, `minus`, `Page Down`, `↑`, `F11`… The French names
  (`Maj`, `moins`, `Page suivante`…) are accepted too.

- **Remove a shortcut**: an empty value, `""`. The action stays in the menu.

- **The keys**: `nouvel_onglet` (new tab), `fermer_onglet` (close tab), `nouvelle_fenetre`
  (new window), `connexions` (SSH connections), `copier` (copy), `coller` (paste),
  `rechercher` (search), `onglet_suivant` (next tab), `onglet_precedent` (previous tab),
  `plein_ecran` (full screen), `zoom_plus`, `zoom_moins`, `zoom_normal`, `commande_precedente`
  (previous command), `commande_suivante` (next command), `aide` (help) and `reglages` (the
  settings window, with no default shortcut).

- **Always available** (not changeable, so that the keyboard can reach everything): Ctrl+Tab
  and Ctrl+Shift+Tab, Alt+1 to Alt+9, Ctrl+Page Down and Ctrl+Page Up.

- **Reserved for the programs**: Tab, F1 and F10 cannot be taken. Ctrl+letter (Ctrl+C,
  Ctrl+D, Ctrl+Z, Ctrl+L…), Alt+letter (Alt+B, Alt+F… for line editing), Ctrl+Alt+letter, as
  well as Ctrl+Space and Ctrl+`[ \ ] ^ _ @`, stay with the shell and the programs: Pupitre
  refuses them. Add Shift (Ctrl+Shift+K, Alt+Shift+B) or use Super. Without Ctrl, Alt or
  Super, only function keys (F2 to F24) are accepted, so as not to steal keystrokes from the
  shell.

- Shortcuts follow the key, as above: they work with your layout.

- **If there is an error** (unknown key, refused combination, same combination given to two
  actions), Pupitre shows a message with the faulty line; the actions concerned keep their
  default shortcut and the rest of the configuration applies normally.

- The menu shows the shortcuts in use. The change applies as soon as you save.

## 3. Tabs and windows

- **Open**: Ctrl+Shift+T, the "+" button just after the last tab (tooltip "New tab", with the
  shortcut in use) or menu ▸ "New tab". The new tab uses the shell of the active tab (fish
  from a fish tab); from an SSH connection, or in a new window, it opens the shell from the
  settings.

- **Open with another shell**: menu ▸ "New tab with", then the shell you want (see section 9).

- **Rename**: double-click the tab's name, or right-click ▸ "Rename tab", or menu ▸ "Rename
  tab". Leaving the name empty goes back to the automatic title.

- **Automatic title**: the title sent by the running program, otherwise the current folder.

- **Reorder**: drag the tab with the mouse.

- **Move to a new window**: right-click the tab, or menu ▸ "Move to a new window". You can
  also drag the tab out of the window.

- **Active tab**: it is marked by a thick line under its name, a background joined to the
  terminal and the flag ⚑ before the title, not only by its color. Orca does not read the
  flag: it already says which tab is selected.

- **Close**: Ctrl+Shift+W, or with the mouse the tab's "×" button. If a command is still
  running, Pupitre asks for confirmation: "A command is running in this tab. Close anyway?".
  "Cancel" is the default choice, and Esc cancels too. Closing a window asks the same question
  for all its tabs.

- **Shell exited**: `exit` (or Ctrl+D) closes the tab, even after a failed command; the last
  tab closes the window. If the shell stops before showing its prompt (an error in
  `.bashrc`…) or if it is killed, the tab stays open with the message "The shell has exited
  (code N). Press Enter to open a new one." For an SSH connection or an editor, the message
  talks about the program, and Enter opens a shell; its tab only closes on its own if the
  program ends without an error (a dropped connection keeps its tab).

- **Bell**: when a program rings the bell, Pupitre makes no sound. The screen flashes briefly
  (at most 3 times per second; replaced by a simple marker if the desktop asks to reduce
  animations). In a hidden tab, the tab's name gets the ● marker and Orca reads it "title,
  bell".

### Tab mode

Pupitre marks the tabs where a mistake is costly, with four modes. Each mode has a symbol and
a word in the tab's name; color is only a reinforcement, never the only sign.

| Mode | Tab label | Color (in addition) | When |
|---|---|---|---|
| SSH | `⇄ user@server` | blue | an SSH connection is open in the tab |
| ADMIN | `⚙ ADMIN · ⇄ user@server` | yellow | SSH connection with an account from the `admins` list |
| ROOT | `⚠ ROOT · title` | red | the tab's shell, or a program started from it, runs as root (`sudo`, `su`, `doas`…), or you are root on the server |
| AI | `✦ AI · Claude Code` | purple | an AI assistant is running in the tab |

- **Striped frame**: in ROOT, a striped frame surrounds the tab's terminal (two striped
  colors, so it is visible even without telling colors apart).

- **Window title**: it starts with "ROOT · ", "ADMIN · " or "AI · " when the active tab is in
  that mode. The SSH mode adds nothing to the window title.

- **Orca**: when changing tabs, Orca reads the name with the mode, for example "title, root"
  or "web-server, SSH connection". In the active tab, Orca also announces the change: "Root"
  when entering root, "End of root" when leaving it, "SSH connection to deploy@web-server",
  "Admin". A change in a hidden tab is not announced (only its name changes), nor while the
  tabs are being restored at startup.

- **AI assistants**: Pupitre recognizes right away `claude` (Claude Code), `codex`, `aider`,
  `copilot` (GitHub Copilot), `opencode`, `qwen` (Qwen Code), `toad`, `pi`, `nanobot` and
  `tiny-agents`. The `✦ AI · name` mark is added to the others: `✦ AI · ⚠ ROOT · Claude Code`;
  the color and frame are those of the most important mode (ROOT, ADMIN, SSH, then AI).
  Orca reads "title, conversation with Claude Code" (the ✦ symbol is not read) and announces
  "Conversation with Claude Code" when it starts, "End of the conversation with Claude Code"
  when it ends. In an SSH connection, the mark shows the SSH target after "✦ AI · " instead of
  the assistant's name. For another assistant, add its process name: `ia = ["my-assistant"]`.

- **Settings**: the `[modes]` section of `pupitre.toml`. `indiquer = false` removes all the
  display and announcements, AI mark included. `admins` lists the SSH accounts that can become
  root, for example `admins = ["deploy", "mary@web-server"]`: `deploy` applies to any server,
  `mary@web-server` to this server only. Changes apply without restarting.

Limits to know:

- **Remote** root is only recognized when the program's title starts with `root@` or when the
  prompt ends with `#`. The ROOT mode is kept until a prompt that ends with `$` or `%`, or
  that starts with `user@`.

- `run0` (systemd) is not detected: the ROOT mode is not shown.

- Only the first SSH hop is known: with `ssh a` then `ssh b` from `a`, the tab shows `a`.

- `scp`, `git push` and `ssh host command` do not change the tab's mode.

## 4. Moving around with the keyboard and Orca

All of Pupitre can be used with the keyboard.

- **Leave the terminal**: Ctrl+Tab goes to the next element, Ctrl+Shift+Tab to the previous
  one. The tour includes, depending on what is shown: the message bar, the search bar, the tab
  bar, the "New tab" button (+), the menu button, then the terminal.

- **Open the menu**: Ctrl+Tab to the "Menu" button, then Enter.

- **Help**: Ctrl+Shift+H, or menu ▸ "Help", opens this help in a "Pupitre help" window; it
  is included in Pupitre and works without a network. On the left, the list of sections and
  the "Search the help" field; on the right, the text of the chosen section, which you read
  with the cursor like any text. Ctrl+Tab moves from one area to the other, Esc closes the
  window. `pupitre help` shows the same help in the terminal.

- **About**: menu ▸ "About Pupitre" (after "Help") shows the version, the project's website,
  the license (GNU GPL version 3 or any later version) and, in "Credits", the included fonts
  with their license (SIL Open Font License 1.1). A single window; Esc closes it.
  `pupitre -v` (or `--version`) shows the version in the terminal, for example
  "pupitre 0.6.0".

- **Orca** reads the terminal text, the names of the tabs, the menus, the dialogs and every
  Pupitre message. When the focus reaches the tab bar, Orca also mentions the tabs that report
  something (bell, finished command, notification).

- **Keyboard layout**: on the right of the tab bar, before the menu, the country's flag shows
  the current layout, followed by the variant when it is not the usual layout of the country
  (for example the French flag and "Dvorak"; the flag alone for AZERTY). An unrecognized
  country shows the full name. Every layout change is announced: "Keyboard layout: French
  (Dvorak)", even if the indicator is hidden; in screen review, Orca reads the same name. The
  indicator is not part of the Ctrl+Tab tour; the `bandeau_clavier` setting chooses the flag
  (default), the full name, a short code ("fr dvorak") or nothing.

- **Dialogs**: Esc always cancels; the default button is the safe choice.

- **Visible focus**: the active element is always outlined.

- Information never goes through a single channel: a color or a symbol is always doubled by a
  text read by Orca.

## 5. Copy, paste, search

### Copy and paste
- **Copy** the selection: Ctrl+Shift+C.

- **Paste**: Ctrl+Shift+V. Pasting is safe: pasted text does not run on its own, even if it
  contains a line break, in the shells that allow this.

- **Primary selection**: selecting text then clicking with the middle button pastes it, as
  everywhere on Linux.

- **Automatic copy**: text selected with the mouse is copied to the clipboard as soon as the
  button is released; Ctrl+Shift+V pastes it. To turn it off: `copie_selection = false` in
  `pupitre.toml`. Searching does not touch the clipboard. Careful: a password or a secret
  selected with the mouse is copied too, and other applications can read the clipboard.

### Cut
**Cut** (terminal menu below) copies the selection then deletes it from the command being
typed. It only works on text selected in the command typed at the prompt, and present only
once in that command; otherwise Pupitre says so and touches nothing.

### Terminal menu
Right-click in the terminal, **Shift+F10** or the keyboard's **Menu** key open a menu: "Cut",
"Copy", "Paste", "Search…". Under a program that uses the mouse, Shift+right-click.

### Links
Web addresses written in the terminal are recognized. **Ctrl+click** opens them in your
browser. Pupitre never opens them on its own.

### Search the history
- Ctrl+Shift+F opens the search bar above the terminal.

- Type the text you are looking for; the "Regular expression" box allows an advanced search.

- **Enter**: previous match (going up). **Shift+Enter**: next match. The "Previous" and
  "Next" buttons do the same.

- **Esc** closes the search and goes back to the terminal.

- An invalid regular expression is reported in the field's tooltip.

### History
Each tab keeps the last 10,000 lines, in memory only (adjustable with `historique_lignes`).
Nothing is written to disk.

## 6. Text size and full screen

- **Ctrl+plus** makes the text larger, **Ctrl+minus** smaller, **Ctrl+0** goes back to the
  normal size. Also in the menu.

- Zoom goes up to 200 % by default (adjustable up to 500 % with `zoom_max_pourcent`).

- **F11** enters and leaves full screen.

## 7. Pupitre messages

Messages are shown in a bar between the tab bar and the terminal. Each message is read by
Orca as soon as it appears.

- A **temporary** message disappears on its own after a few seconds.

- A **persistent** message (for example a configuration error) stays until the problem is
  fixed, or until you close it with its "Close this message" button.

- To reach it with the keyboard: Ctrl+Tab from the terminal.

### Notifications: tabs, desktop notifications, copies

Pupitre never makes a sound. Each event is shown by a text read by Orca, never through a
single channel: a desktop notification is always doubled by an indicator on the tab.

- **Command finished** in a hidden tab (or in a window that is not active): the tab gets ✓
  (command succeeded) or ✗ (command failed). Orca reads the tab's name followed by
  ", command succeeded" or ", command failed". If no Pupitre window is active and the command
  took more than 10 seconds, a desktop notification is added.

- **Program notification** (OSC 9 and OSC 777 sequences, used by some tools): the tab gets ●
  (", notification" for Orca) and a desktop notification is sent, with the title given by the
  program, otherwise the tab's name. Clicking the notification shows the window and the tab.

- **Bell**: ● on the hidden tab, without a desktop notification.

- **Copy by a program** (OSC 52 sequence): the text is put in the clipboard and the message
  bar announces, for 3 seconds, "A program copied N characters." Reading the clipboard is
  never allowed to a program.

- An indicator disappears when the tab becomes active (or at the next keystroke). The same
  tab notification is not repeated more than once every 10 seconds, and the desktop's "Do
  not disturb" mode is always respected.

- Each box is set in the `[notifications]` section of `pupitre.toml` (see section 11). An
  indicator box (`fin_commande_onglet`, `programme_onglet`) set to `false` only turns the
  indicator off if no desktop notification is sent: when one is sent, the tab always gets its
  indicator.

- **Claude Code**: on a terminal it does not know, Claude Code only sends notifications if,
  in its notification channel setting, you choose `iterm2` or `ghostty`. Pupitre understands
  both channels (OSC 9); this choice is made in Claude Code, not in Pupitre.

## 8. SSH connections, passphrases and keyring

### The "SSH connections" window
Ctrl+Shift+O, or menu ▸ "SSH connections…".

The list first shows the connections saved in Pupitre, then the servers described in your
`~/.ssh/config` (read only: Pupitre never changes this file).

- **Connect** (or Enter on a line): opens a new tab that runs `ssh` to this server. Pupitre
  uses OpenSSH as is.

- **Add…**: name, host, user (optional), port (optional), key (optional).

- **Edit…** and **Delete**: only for the connections saved in Pupitre. Deleting asks for
  confirmation.

- **Close** or Esc closes the window.

Connections are saved in `~/.config/pupitre/connexions.toml`. This file can also be edited by
hand (the setting names are in French):

```toml
[[connexion]]
nom = "Office server"
hote = "server.example.org"
utilisateur = "me"
port = 2222
cle = "~/.ssh/id_ed25519"
```

A host or a user cannot start with "-" or contain a space: this protects against hidden
options.

### The SSH agent
In Pupitre, an SSH agent is always available: Pupitre uses your session's agent if it works,
otherwise it finds one of yours that is already running, otherwise it starts one. All of
Pupitre's shells benefit from it, `git` included. Your desktop's environment is never
changed: a `git` started outside Pupitre is not affected.

If no agent is possible, Pupitre says so: "SSH agent unavailable: passphrases will be asked
for at each connection."

### Passphrases
When an SSH key asks for its passphrase (through `ssh`, `git fetch`, `git push`…), Pupitre
opens a small accessible window instead of the question in the terminal.

- Type the passphrase, then Enter or "OK".

- The **"Save in the keyring"** box is ticked when a keyring is available. The passphrase is
  then stored in your desktop's keyring (GNOME Keyring, KWallet… through the Secret Service),
  never in a file. The next times, the key is loaded into the agent on its own: no more
  questions.

- Esc refuses, without saving anything.

- A wrong passphrase is asked for again: "Wrong passphrase. …".

Possible messages:
- "Keyring locked: the passphrase cannot be saved." — unlock your keyring (usually when you
  log in);

- "No keyring available: the passphrase will be asked for every time.";

- "The keyring is not responding right now: the passphrase cannot be saved this time." — the
  connection works, the passphrase will be asked for again next time;

- "The saved passphrase for … no longer works; it has been forgotten. You will be asked for
  it again." — for example after changing the passphrase.

To make Pupitre forget a saved passphrase: open your keyring manager ("Passwords and Keys" /
Seahorse on GNOME and XFCE, KWalletManager on KDE) and delete the entry "Pupitre — passphrase
for …".

### Other SSH questions
- **Unknown server**: on the first connection, OpenSSH asks whether you trust the server.
  Pupitre shows the question with the fingerprint; choose "Trust and connect" or "Refuse".
  The check remains OpenSSH's.

- **Confirm key use**: for a key added with confirmation, "Allow" or "Refuse".

- **Other questions** (a server's password, a git login over HTTPS…): an "SSH question"
  window with an input field.

## 9. Shells and prompt

- **Shell used**: by default, your login shell. The `shell` setting lets you choose another
  one (`shell = "fish"`).

- **"New tab with" menu**: lists the installed shells, as well as the commands you declare
  yourself (`[[shells]]` section of `pupitre.toml`).

- **Supported shells**:

  - fully: bash, zsh, fish, nushell (prompt, end of command, current folder);

  - prompt only: elvish, xonsh, tcsh, ion, PowerShell;

  - any other shell: started as is.

- **Your files are never changed**: `~/.bashrc`, `~/.zshrc`, the configuration of fish and
  nushell stay untouched. Pupitre loads them first, then adds its integration.

- **Prompt**: if Starship is installed (`sudo apt install starship`), Pupitre shows its prompt
  on two lines:

  ```
  14:02:37 charge 0.42 git:main Δ●○
  ⌁⌁⌁user@machine ~/Projects/pupitre λ
  ```

  First line: time, machine load ("charge"), git branch and its state (Δ modified, ● staged,
  ○ untracked). Second line: ⌁⌁⌁ if you are connected through SSH, ⚙⚙⚙ on a production
  server, then user, machine, folder and the λ symbol (red if the previous command failed,
  except with elvish; `#` for root, `»` over SSH).
- **Change the prompt**: edit `~/.config/pupitre/starship.toml`, in Starship's format. This
  file is created the first time Pupitre starts and is never overwritten. Your
  `~/.config/starship.toml` is not used by Pupitre, which leaves your other terminals
  untouched. Use color names (`green`, `red`, `blue`…) so that the prompt follows the theme
  and keeps good contrast.

- **Keep your own prompt**: `invite = "shell"` in `pupitre.toml`.

- **Without Starship**, each shell keeps your usual prompt; a single message explains how to
  install Starship.

- **Missing shell**: the tab opens with your login shell and a message gives the install
  command, for example "sudo apt install fish".

## 10. End of commands and moving between commands

These features work with bash, zsh, fish and nushell.

### Announcing the end of a command
When a command lasts **5 seconds or more**, Orca announces its end and its result:
- "Command finished in 12 s." if it succeeded;

- "Command failed, code 2, in 12 s." if it failed;

- beyond one minute: "… in 2 min 5 s" ("in 2 min" exactly);

- if the shell does not give the duration: "Command finished." or "Command failed, code 2."
  (with the `"toutes"` setting only: without a duration, a command is never "long");

- with `"toutes"`, a command of less than a second: "Command finished in less than a
  second."

Shorter commands (`ls`, `cd`…) are not announced: Orca already reads what they show, and an
announcement after every command would become tiresome.

The `annonce_fin_commande` setting in `pupitre.toml`:
- `"longues"` (default): commands of 5 seconds or more;

- `"toutes"`: every command;

- `"aucune"`: never.

No announcement for a command that ends in a hidden tab or in a window that is not the active
window, nor for commands already finished when Pupitre is reopened after an incident. The
announcement is "polite": Orca says it without interrupting what it is reading.

### Moving from one command to another
- **Ctrl+Shift+↑**: previous command. **Ctrl+Shift+↓**: next command.

- The terminal scrolls to put the command's prompt line at the top, and Orca reads:
  "Command: git fetch", followed by ", failed, code 1" if it failed. The text read is what
  you typed, without the prompt. If the shell does not report where the prompt ends, the
  whole line is read, prompt included. An empty command is announced "Empty command."

- At the end of the list: "No command before." or "No command after."

- Navigation targets the commands already run, not the bottom prompt, where you already are;
  a command that has left the terminal history (see `historique_lignes`) is forgotten.
  Commands are still found after a change of window width or text size.

- When a full-screen program is shown (`vim`, `less`, `htop`, `mc`…), Ctrl+Shift+↑ and
  Ctrl+Shift+↓ send nothing to the program and Orca announces "Navigation unavailable during
  a full-screen program." Quit the program to navigate again.

- If a program is writing when you press the key, navigation waits a moment (at most one
  second) for a safe place in its output. If it cannot happen (for example a program leaves
  an unfinished control sequence), Orca announces "Navigation not possible right now.": try
  again a little later.

- Resizing the window or changing the text size holds back the display of program output for
  about 200 milliseconds after the end of the zoom or the resize (up to 2 seconds during a
  continuous resize), the time to find the command lines again; nothing is lost.

- After a recovery (Pupitre reopened), the commands already done are used for navigation, but
  only those the background process has kept; if a command is missing, navigation simply goes
  to the next one.

- The arrows alone (↑ and ↓) stay with the shell and the programs: in the shell, they bring
  back the commands already typed; in `less`, `htop`, `vim`…, they move the cursor.

## 11. Configuration: `pupitre.toml`

The file `~/.config/pupitre/pupitre.toml` is created the first time Pupitre starts, with a
comment for each setting. It can be edited with any text editor. Setting names and values are
in French (`police`, `theme = "sombre"`…): write them as shown in the tables below.

**Menu ▸ "Settings…"** opens the "Pupitre settings" window: font and size, theme, shell,
prompt, end-of-command announcement, copy on selection, keyboard indicator and the six
notification boxes. Each field has its label; Tab follows the order on screen; Esc closes the
window. Each change is saved at once in `pupitre.toml` (message "Saved.") and applied to all
windows, without touching your comments, the order of the keys or the keys the window does
not know; the old content is kept in `pupitre.toml.bak`. If the file contains an error, the
window opens read-only and asks you to fix it first: it never overwrites an invalid file.
Shortcuts are changed in the file (`[raccourcis]` section, key `reglages` to open this
window). The "Open the configuration file…" button, at the bottom of the window, opens
`pupitre.toml` in your editor, including to fix an error.

**The menu** also opens the files directly in your text editor: "Edit the configuration…"
(`pupitre.toml`), "Edit the prompt…" (`starship.toml`), "Edit the connections…"
(`connexions.toml`). If no application is associated with `.toml` files on your system,
Pupitre uses your default text editor (the one for `.txt` files), without asking you which
one to use. A missing file is created first, with comments in Pupitre's language; an
existing file is never changed. Pupitre announces "Changes apply as soon as you save". If no
editor opens, Pupitre shows a message with the full path of the file, to open yourself.

- **No need to restart**: each save is applied at once to all windows.

- **If there is an error**, Pupitre keeps the previous configuration and shows a message with
  the faulty line and the reason. It never crashes because of the file.

- Deleting a line goes back to the default value.

- `pupitre check` checks the file without opening a window.

| Setting | Default | Values |
|---|---|---|
| `police` (font) | `"Luciole Mono 11"` | font name and size, e.g. `"Iosevka 13"` |
| `theme` | `"systeme"` | `"systeme"` (system), `"sombre"` (dark), `"clair"` (light), `"contraste-sombre"` (high contrast dark), `"contraste-clair"` (high contrast light), or the path of a theme file |
| `curseur_clignote` (blinking cursor) | `false` | `true` or `false` |
| `historique_lignes` (history lines) | `10000` | 0 to 1,000,000 |
| `zoom_max_pourcent` (maximum zoom) | `200` | 100 to 500 |
| `shell` | `""` (login shell) | name or path, e.g. `"fish"` |
| `invite` (prompt) | `"starship"` | `"starship"` or `"shell"` |
| `annonce_fin_commande` (end-of-command announcement) | `"longues"` | `"longues"` (long), `"toutes"` (all), `"aucune"` (none) |
| `copie_selection` (copy on selection) | `true` | `true` or `false` |
| `bandeau_clavier` (keyboard indicator) | `"drapeau"` | `"drapeau"` (flag), `"nom"` (name), `"code"` or `"masque"` (hidden) |
| `[notifications]` | all `true` | see below |
| `[modes]` | `indiquer = true`, empty lists | `indiquer`, `admins`, `ia`: see "Tab mode" (section 3) |
| `[raccourcis]` (shortcuts) | no change | see "Changing a shortcut" (section 2) |
| `langue` (language) | `""` (system language) | `"fr"`, `"en"`, `"es"`, `"it"`, `"de"`, `"nl"`; applied the next time Pupitre starts |

The `[notifications]` section has six boxes, each `true` (yes, default) or `false` (no):

| Key | Effect |
|---|---|
| `fin_commande_onglet` | ✓ or ✗ on the tab when a command finishes in a tab that is not shown (also set, even when `false`, when a desktop notification is sent) |
| `fin_commande_bulle` | desktop notification for a command of more than 10 s finished when no window is active |
| `programme_onglet` | ● on the tab for a program notification (also set, even when `false`, when a desktop notification is sent) |
| `programme_bulle` | desktop notification for a program notification |
| `presse_papiers` | accept (and report) the copies requested by a program; when `false`, they are refused |
| `cloche_onglet` | ● on the hidden tab where the bell rang |

Example of declared shells (the first item of `commande` is the program, not starting with
`-`):

```toml
[[shells]]
nom = "Server"
commande = ["ssh", "server"]
```

The cursor is a block, steady by default. If it is set to blink, it stays steady when the
desktop asks to reduce animations.

## 12. Themes and colors

- `theme = "systeme"` follows the light or dark setting of your desktop, live.

- `"sombre"`: dark theme (adjusted Catppuccin Mocha). `"clair"`: light theme (adjusted
  Catppuccin Latte).

- `"contraste-sombre"` and `"contraste-clair"`: **high contrast** themes. The text and the 16
  colors reach at least 7:1 (WCAG AAA level). Very dark gray background (`#2a2a2a`) or very
  light gray (`#f5f5f5`), softer than pure black or white. They can also be chosen in the
  settings window.

- **Guaranteed contrast**: the 16 colors of every theme reach at least 4.5:1 (WCAG AA level)
  on their background, 7:1 for the high contrast themes.

- **Dimmed text**: if a program asks for dimmed text and this would bring the contrast below
  4.5:1, Pupitre shows it in its normal color.

### Creating your own theme
Create a file, for example `~/.config/pupitre/themes/my-theme.toml`, then give its path:
`theme = "~/.config/pupitre/themes/my-theme.toml"`. Everything is optional: the theme starts
from a built-in theme and only changes what you specify.

```toml
nom = "my theme"           # otherwise: the file name
base = "sombre"            # or "clair", "contraste-sombre", "contraste-clair"
minimum = 7                # minimum contrast checked (at least 4.5; otherwise the base's)
fond = "#1e1e2e"           # background
texte = "#cdd6f4"          # text
curseur = "#f5e0dc"        # cursor
selection_fond = "#45475a"
selection_texte = "#cdd6f4"
palette = ["#...", …]      # exactly 16 colors
[couleurs]                 # or color by color
8 = "#8a8ea6"
[roles]                    # use of a color: "texte" (text), "fond" (background), "texte et fond"
7 = "fond"
```

The theme is reloaded at each save. Pupitre checks its contrast: a problem gives a precise
warning (colors, contrast obtained, minimum), but the theme is applied anyway.
`pupitre check --theme PATH` does the same check without opening a window.

## 13. Fonts

- Default: **Luciole Mono**, 11 points, included with Pupitre. It is a monospace version of
  Luciole, a font designed for visually impaired people by Laurent Bourcellier and Jonathan
  Perez; Creative Commons Attribution 4.0 license.

- Also included: **B612 Mono** (`police = "B612 Mono 11"`), the former default font.

- Also included: **Atkinson Hyperlegible Mono**, designed for visually impaired people:
  `police = "Atkinson Hyperlegible Mono 12"`.

- Also included: **IBM Plex Mono** (`police = "IBM Plex Mono 12"`), **Nordwand Mono**
  (`police = "Nordwand Mono 12"`) and **Ioskeley Mono** (`police = "Ioskeley Mono 12"`), each
  in regular, bold, italic and bold italic, under the SIL OFL 1.1 license.

- `pupitre fonts` lists, one per line, the usable monospace fonts; those that come with
  Pupitre are followed by "(included with Pupitre)".

- Any monospace font installed on your system can be used: give its name and size in
  `police`, for example `police = "Iosevka 13"`. A font installed while Pupitre is open is
  taken into account without restarting.

- If the requested font is not found: "Font "…" not found: Luciole Mono used instead."

- Pupitre never downloads fonts.

## 14. Command-line commands

| Command | Effect |
|---|---|
| `pupitre` | opens a window (in the Pupitre already running, if there is one) |
| `pupitre check` | checks the configuration and the contrast of the themes |
| `pupitre check --theme PATH` | checks a theme file |
| `pupitre help`, `pupitre aide` | shows this full help in the terminal |
| `pupitre --help`, `pupitre -h` | shows the summary of the commands |
| `pupitre -v`, `pupitre --version` | shows the version ("pupitre 0.6.0") |
| `pupitre fonts`, `pupitre polices` | lists the usable monospace fonts, those included with Pupitre being marked |
| `pupitre shells` | lists the installed shells, how well they are supported, and the install command for the missing ones |

Exit codes of `pupitre check`: 0 no problem, 1 problem found, 2 malformed command.

## 15. If something goes wrong

Pupitre is made of two programs: the window (`pupitre`) and a background process
(`pupitre-fond`) that runs the shells.

- **If the window crashes**, your shells keep running. Start Pupitre again: it reopens your
  windows and tabs and shows their recent content again.

- **If the background process stops**, the open shells are lost. Pupitre says so — "The
  background process has stopped: the open shells are lost." — and offers the "Open a new
  terminal" button.

- **The shell does not start**: "The shell could not be started: …", with the reason.

- **Invalid configuration or theme**: the previous configuration is kept, the faulty line is
  shown.

- After the computer restarts, Pupitre starts from scratch: nothing is kept on disk.

## 16. Privacy

- Pupitre never connects to the Internet on its own: no statistics, no update check, no crash
  report.

- The terminal history and the sessions are never written to disk.

- Passphrases are never written in clear: only in the keyring, and only if you asked for it.

- Links only open on your Ctrl+click.

## 17. Files used by Pupitre

| File | Role |
|---|---|
| `~/.config/pupitre/pupitre.toml` | configuration |
| `~/.config/pupitre/connexions.toml` | SSH connections saved in Pupitre |
| `~/.config/pupitre/themes/*.toml` | your themes (recommended location) |
| `~/.config/pupitre/starship.toml` | prompt |
| `~/.ssh/config` | read only, never changed |
| `/run/user/<number>/pupitre/` | communication between the window and the background process (deleted when it stops) |

Configuration files are saved safely: a power cut during saving never leaves a half-written
file.

## 18. Planned for later

- Pupitre in Spanish, Italian, German and Dutch, following the system language.

- A language choice screen the first time Pupitre starts.
