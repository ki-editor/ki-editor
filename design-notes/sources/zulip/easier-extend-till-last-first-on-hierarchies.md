# Easier Extend till Last_First on hierarchies

> Text extracted from a Zulip thread export (ki-editor org). Unedited.






🌱 Feature Add a description

🌱 Feature  Easier Extend till Last/First on hierarchies

Search

haxfn MOVED





NOV 21, 2025
11:52 PM

I did not know until today.. that Ki had $
(resolves my annoyance with trailing whitespace:
A $ h alt+backspace would delete the trailing whitespace i think)
I think $ = / W
I came accross $ in the "Paste without automatic gap insertion" recipe.
NOV 22, 2025

WJH MOVED

6:10 AM

$=/ W

This is true
MOVED

It wasn't exposed because I think it's quite against the positional keymap philosophy, and it's a little incoherent

6:11 AM

You
MOVED

Perhaps what we can do better, is to promote the keybinding of Char to a non-shifted key

6:12 AM
DEC 9, 2025

haxfn MOVED

11:53 AM

WJH MOVED

11:54 AM

It was implemented, but eventually reverted in https://github.com/ki-editor/ki-editor/pull/729 (https://github.com/kieditor/ki-editor/pull/729)

11:56 AM

haxfn MOVED

11:56 AM

what do you think of this though: i usually immediately press a to enter line mode after finishing edits on a line
A related issue is at https://github.com/ki-editor/ki-editor/issues/597 (https://github.com/ki-editor/ki-editor/issues/597)
MOVED

This might be related as well https://github.com/ki-editor/ki-editor/issues/749 (https://github.com/ki-editor/kieditor/issues/749)
WJH
EDITED

WJH said:
It was implemented, but eventually reverted in https://github.com/ki-editor/ki-editor/pull/729 (https://github.com/kieditor/ki-editor/pull/729)
These are very good points.

12:07 PM

Brain dump: pressing s in line mode should go to position of last selection inside the line.
i.e the anchor is set to the last word selection (the inserted text)
MOVED

a s y should go to the first word in the line

12:09 PM

EDITED

might be a terribly unbaked idea.

12:09 PM

EDITED

I think it might be useful if we can somehow be able to do:
• char
◦ w W y go to the first/last char of current subword
◦ s W y go to the first/last char of current word selection
◦ d W y go to the first/last char of current syntax selection
◦ a W y go to the first/last char of current line selection
• word
◦ go to the first/last word of current syntax selection
◦ go to the first/last word of current line selection
• syntax
◦ go to the last node of current line selection
This requires well defined a vertical hierarchy between the selection(primary) modes.

12:10 PM

Its amazing the / swap cursor solves so much of this via a / s d / s
swap cursor utilises the achors
maybe we could generalize anchors

WJH MOVED

12:13 PM

first word in the line
Isn't this currently available via a s ?

12:14 PM

haxfn EDITED

12:15 PM

maybe we could generalize anchors
Please elaborate, I'm interested to know how it works
MOVED

It is available yes, similarly a / s is for last word of line
WJH

WJH MOVED

12:17 PM

Anyway putting the existing frameworks aside, how would you imagine generalizing anchors?

haxfn MOVED

12:18 PM

EDITED

I don't have a clear idea now. Will give this some more thought.

12:22 PM

EDITED

Additionally, I want to note that Generalisation of Anchor might be related to #Features > Replace & Swap submode utilizing
selection modes

12:22 PM

MOVED

By related I mean:

12:25 PM

WJH said:
Replace the <selection mode> selection with the current selection.

For example:
Word -> Replace submode -> Line

means Replace the current line with the current word.
MOVED

It might make sense to introduce the current selection as the third "anchor"

12:26 PM

WJH
EDITED

@WJH now that the line mode's override of going to the line indent is removed,
is there still a faster way that d i i i a to go to indent line above?

12:47 PM

WJH MOVED

12:49 PM

For example:

12:50 PM

Do you mean parent lines?
MOVED

fn hello() {
bar();
foo();
}

Say the selection is foo(); , you want to jump directly to fn hello() { ?

haxfn MOVED

12:50 PM

EDITED

Ah.. were you going to say syntax jump?

12:50 PM

MOVED

I have to start using more of syntax jump

12:51 PM

WJH MOVED

12:51 PM

yes

Nope
MOVED

But yes, we have to use Line or Syntax jump for now

12:52 PM

EDITED

Until we reintroduce the Parent Line movement

12:52 PM

You

Notification Bot  MOVED

26 messages were moved here from 

🛟 Help > general chat by haxfn .

haxfn MOVED
1. feat(normal_mode): escape selects inserted texts #749 (https://github.com/ki-editor/ki-editor/issues/749)
2. # revert(editor): enter normal mode select selection before cursor #729 (https://github.com/ki-editor/ki-editor/pull/729)
3. "Change" command after I finish with '<Esc>' leaves a single character cursor at end of area #597 (https://github.com/kieditor/ki-editor/issues/597)

1:06 PM
1:23 PM

Enter Line selection mode
Execute Insert After
Type in a new word, say foo
Press esc to enter normal mode
I expect the cursor to be at somewhere near foo, but the cursor goes to the first non-whitespace charact

DEC 12, 2025

Notification Bot  MOVED

This topic was moved here from 

⚙️ Feature - Old > Generalized Anchors by haxfn .

9:09 PM
JAN 15, 2026

haxfn MOVED

7:29 AM

MOVED

TLDR:

7:29 AM

MOVED

haxfn said:
I think it might be useful if we can somehow be able to do:
• char
◦ w W y go to the first/last char of current subword
◦ s W y go to the first/last char of current word selection
◦ d W y go to the first/last char of current syntax selection
◦ a W y go to the first/last char of current line selection
• word
◦ go to the first/last word of current syntax selection
◦ go to the first/last word of current line selection
• syntax
◦ go to the last node of current line selection
This requires well defined a vertical hierarchy between the selection(primary) modes.

7:29 AM

Bringing this up. This idea is orthogonal to set theory idea for extended selection.

Its amazing the / swap cursor solves so much of this via a / s d / s
swap cursor utilises the achors
maybe we could generalize anchors
WJH said:
first word in the line
Isn't this currently available via a s ?

7:29 AM

w W y in terms of keymap it is not a good idea since we ought to freely change selection modes and w W is not in line with

7:31 AM

MOVED

the nature of g is that it has two anchors.

7:32 AM

MOVED

thus requiring g a / s

7:34 AM

EDITED

foo, bar, [baz], spongebob(squarepants)

7:39 AM

MOVED

MOVED

that

pressing g
foo, bar, ([baz]), spongebob(squarepants)

pressing a
foo, bar, ([baz]), spongebob(squarepants)

pressing p
foo, bar, [baz], spongebob(squarepants)())

MOVED

g a p

7:40 AM

WJH MOVED

7:44 AM

haxfn MOVED

7:46 AM

Sorry I don't quite get what this mean
even I don't have a clear idea sorry. But: the main idea is to somehow g a / s remove / from this ?

WJH

7:48 AM

haxfn

7:50 AM

Do you mean you want to remove the need of having to press / when executing g a / s ?
yes, generally I want to use one of the anchor as an exclusive navigation inside of the extended selection

EDITED

[foo] {baz} (bar)

7:50 AM

my exclusive navigation i mean one of the anchors should never leave the extended selection

7:51 AM

thus making something like extending till the first in the selection, possible, without leaving the extended selection

7:51 AM

I'll ping if I have a good idea. So far none sorry for the noise.

7:52 AM

WJH

7:57 AM

No worries, let it flow, I believe ideas can only be crystallized when they are being articulated
You

Riolku

10:12 AM

haxfn EDITED

10:15 AM

i think the approach is also similar

10:16 AM

ga/s
to
gap
gay

10:17 AM

This sounds similar to my idea about Bounded selections?
yes the the aim is the same: first/last selection of extended selection

APR 15

haxfn

7:47 AM

Notification Bot  said:
This topic was moved here from #Features>Generalized Anchors by haxfn .
Where did this topic go.. generalized anchors

WJH

Was it related to 

🛟 Help > Selection Anchors ?

haxfn
No

7:48 AM
7:49 AM

WJH

Did I rename the generalized anchor topic to this topic?

7:49 AM

Yes I did.

7:51 AM

