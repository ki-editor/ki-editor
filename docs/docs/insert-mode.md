---
sidebar_position: 7
---

import {KeymapFallback} from '@site/src/components/KeymapFallback';
import {TutorialFallback} from '@site/src/components/TutorialFallback';

# Insert Mode

In this mode, Ki functions like the usual editor, where pressing keys on
the keyboard types them into the current opened file.

## Enter Normal Mode

To enter the normal mode, press `esc` (regardless of keyboard layout).

When entering normal mode, the selection is restored to the unit of the current selection mode
that contains the character before the cursor, if the current selection mode is one of the following:

1. Line
2. Full Line
3. Word
4. Big Word
5. Subword

For example, in Word mode, after typing `Baz` at the end of `fooBar` and pressing `esc`, `fooBarBaz` will be selected,
so that it can be transformed, wrapped or swapped immediately.

If that unit does not touch the character before the cursor (for example, after typing a newline followed by indentation),
or the current selection mode is not one of the above, only one character before the cursor will be selected,
so that the cursor does not jump away from the edit.

<TutorialFallback filename="enter-normal-mode"/>

## Completion dropdown

The following keybindings only work when the completion dropdown is opened.

<KeymapFallback filename="Completion Items"/>

| Label          | Meaning                         |
| -------------- | ------------------------------- |
| `Comp →`       | Next completion item            |
| `← Comp`       | Previous completion item        |
| `Replace Comp` | Replace current completion item |

## Insert Mode Delete MoL

<KeymapFallback filename="Insert Mode Delete MoL"/>

| Label/Keybinding   | Meaning                 |
| ------------------ | ----------------------- |
| `← Kill Line`      | Kill line backward      |
| `Kill Line →`      | Kill line forward       |
| `← Delete Word`    | Delete word backward    |
| `← Delete Subword` | Delete subword backward |
| `Delete Word →`    | Delete word forward     |
| `Delete Subword →` | Delete subword forward  |

## Other

<KeymapFallback filename="Insert"/>

| Label/Keybinding | Meaning            |
| ---------------- | ------------------ |
| `← Line`         | Move to line start |
| `Line →`         | Move to line end   |
