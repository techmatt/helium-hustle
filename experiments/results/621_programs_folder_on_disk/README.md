# 621: a folder on disk that holds every saved program

`check.mjs` walks the done-when list in a real browser (its header has the command): a save, replace, rename
and delete of a program and of a talent setup against `HH_LIBRARY_DIR`, odd names, a page load, an import, a
write that fails, a tab that lost the game, an automated page with no override, and the deploy build. All pass.

By hand, once: the button's request (`POST /__libraries/open`) on Windows opened one Explorer window on the
right folder, its path holding a space.

How it works: [docs/ui/programs.md](../../../docs/ui/programs.md), *The folder on disk*.
