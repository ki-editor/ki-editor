# Feature_ Last in X

> Text extracted from a Zulip thread export (ki-editor org). Unedited.






🌱 Feature Add a description

🌱 Feature  Feature: Last in X

Search

Riolku

First in X is convenient: a s gets you the first word. But the last word is kind of gross: and i kind of want to remove
directionality from ki entirely.





JAN 15
8:30 PM

Instead, let last be a menu that selects the last <current selection mode> in <chosen mode>
last a gets last <current> in linr
last g a works too

WJH

8:38 PM

To select the last word of current line:

8:39 PM

Ah, so it’s kinda like the inverse of using Swap Cursor, instead of selecting the container selection, you select the child
selection first
Using Swap Cursor:
1. Line
2. Swap Cursor
3. Word
Using Last Menu:
1. Word
2. Last Menu
3. Line
And, say, to Delete until EOL, assuming cursor is already at the start of the range to be deleted (let’s refer to “range to be
deleted” as “regio delenda”):
1. Enable selection extension
2. Last menu
3. Line
4. Delete

8:44 PM

This idea is interesting and potentially fill some holes:

8:45 PM

I always wonder what should be the Last word, should it be the Last word of the current line, of the current paragraph, or
whatnot?

EDITED

This Last Menu essentially saves us from needing to decide the first/last selection of some selection modes in an arbitrary
way

8:46 PM

But this Last Menu might not work well for the Syntax Node selection mode, because its First/Last selection is well-defined,
and there’s no ambiguity about it, as in, there’s no other First/Last selection except for the First/Last sibling of the current
node

8:48 PM

In terms of keybinding, I think it fits very well on p , as the Last MoL, where tapping still gives us the Last movement

8:49 PM

haxfn

8:53 PM

Riolku

9:07 PM

Cool idea!
WJH said:
This idea is interesting and potentially fill some holes:

I always wonder what should be the Last word, should it be the Last word of the current line, of the current paragraph, or
whatnot?
It's the last X in the chosen Y
where X is the current selection mode, and Y is the chosen selection mode

9:07 PM

agree, this is not useful for syntax node selection mode

9:07 PM

The other main use for this is like, in syntax node mode, select thr last line

9:08 PM

but it is most useful with Y= line (a)

9:08 PM

WJH
JAN 16

Riolku

Turning last into a MoL is kind of hilarious by the way

4:30 AM

WJH

5:08 AM

Riolku

5:09 AM

the MoL takeover never stops

5:09 AM

Riolku said:
Turning last into a MoL is kind of hilarious by the way
In a good way or bad way?

it's clever
WJH

WJH

5:14 AM

Riolku

5:15 AM

WJH

5:15 AM

Riolku

5:15 AM

I think it will dominate the keymap soon
me too
So many existing keybindings beg for MoL
let me jot down another MoL idea
WJH

in another topic

5:15 AM

WJH

5:16 AM

haxfn

6:55 AM

Riolku said:
let me jot down another MoL idea
Please do!

cool generalisation of core motion in the context of :
hold-y <selection mode> release-y vs g <selection mode>
hold-p <selection mode> release-p vs g / <selection mode>
is this a correct understanding

WJH
haxfn said:

7:00 AM

cool generalisation of core motion in the context of :
hold-y <selection mode> release-y vs g <selection mode>
hold-p <selection mode> release-p vs g / <selection mode>
is this a correct understanding
Should be correct
You

Notification Bot 

A message was moved from this topic to 

🌱 Feature > Thinking: Motion in Current Selection by haxfn .

haxfn

hold-m <selection mode> release-m <jump-seq> could also be another addition right

7:00 AM
7:02 AM

other way to do it: <selection mode> m <jump-seq>

WJH
haxfn said:

7:13 AM

hold-m <selection mode> release-m <jump-seq> could also be another addition right
other way to do it: <selection mode> m <jump-seq>
Do you have an example to demonstrate?

haxfn

[foo, bar, baz]
suppose in line mode, hold-m s release-m:
jump locations become f, b, z

7:21 AM

its the same as
sm
i.e first changing the selection mode
[foo], bar, baz
then jumping
I only wanted to say that the current topic's generalisation could apply to m as well for consistency

7:22 AM

WJH

7:30 AM

Exidex

3:15 PM

How is hold-m s release-m different from s m ?
Riolku said:
the MoL takeover never stops
the moles are taking over!
WJH, You

haxfn

its not different in functionality, just the same way as hold-p <selection mode> release-y is same as g <selection

5:07 PM

mode>

WJH said:
How is hold-m s release-m different from s m ?
not different in functionality at all i guess
WJH

sorry I missed the message

5:07 PM

