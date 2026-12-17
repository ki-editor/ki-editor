# Chording

> Text extracted from a Zulip thread export (ki-editor org). Unedited.






🎹 Keymap Let ideas come to us from all directions so that we may harmonize Ergonomics …
🎹 Keymap  Chording

Search





JAN 13

haxfn MOVED

8:31 AM

MOVED

when we "combine" d and v like a piano chord

8:31 AM

MOVED

we get change

8:31 AM

MOVED

effectively on the left hand it would I think feel like a single press, Hau what do you think?

8:32 AM

EDITED

some of the combinations are
1. hold v tap d tap u (will be Change and Open with gap)
2. v and d are held together and then released gives us access to change menu

8:34 AM

WJH MOVED

8:34 AM

Its a bold idea but how about: suppose d was insert menu and v is as is delete mol

From an implementation point of view I believe this is possible, so if I'm not wrong, you're talking about nesting MOLs, for
example if I hold d , I'll get MOL A, then if I hold another key, say f , I'll get MOL B

haxfn MOVED

8:36 AM

yes.. but there is more:
holding two keys can combine to give a third Mol (but this will be unergonomic)
holding two keys and releasing them will give me a Menu (less unergonomic)
MOVED

hold-v

tap-d

release-v will give me the Change menu

8:37 AM

WJH MOVED

8:39 AM

So kinda like how space k d works

8:39 AM

haxfn EDITED

8:41 AM

Ah so Menu inside MOL
MOVED

yes only here space may be released before k is pressed
WJH

WJH MOVED

8:48 AM

haxfn MOVED

9:03 AM

Question, wouldn't that means the actions inside the nested menu take 3 keys?
it would take 3 keys, i was hoping the two keys pressed on the left would "feel" like a single key press but I think I am wrong
in that.

WJH MOVED

9:05 AM

If we want to do that it would imply Ki allowing true chording under the hood
MOVED

True chording is possible, but very tricky to get right

9:05 AM

MOVED

Because we will have a linger threshold under the hood, which determines whether two keypresses make up a chord, or just
a serial sequence of keypresses

9:06 AM

MOVED

Let say the linger threshold is 300ms, then as long as the two keys, say a and b are pressed together within 300ms, regardless
of whether a or b is pressed first, and a-b chord will be registered

9:07 AM

MOVED

So regardless of the sequence a b or b a , as long as they are pressed together within the linger threshold, it will be
registered as a chord

9:08 AM

MOVED

But the thing about having a threshold is that (based on my experience of using homerow-mods), sometimes you will have
accidentally triggered a chord when you just mean to send two keypresses

9:09 AM

EDITED

And, on the other hand, you might want to trigger a chord, but do so too slowly, then you will unintendedly send two
keypresses

9:10 AM

MOVED

In general, this issue happens with any kind of time-based threshold

9:10 AM

Not just with chording

9:10 AM

MOVED

(Btw Vishal, I think we might need your help to trim this topic, it's too multi-faceted now

)

9:11 AM

You

Notification Bot 

23 messages were moved here from 

🎹 Keymap > Right SoK by haxfn .

9:12 AM

haxfn

this won't happen too often if we keep the threshold low.

9:13 AM

WJH

Also i could i imagine conflicts still occuring in Insert mode as user might write too fast, in such case we should anyway not
register chords since we are in insert mode.

9:13 AM

WJH

9:15 AM

It will be quite fun, I personally haven't tried ZMK's or QMK's chording, I just know that they exists

9:16 AM

What's the first thing you think about using chording?

9:16 AM

haxfn

9:17 AM

WJH

9:17 AM

fd is quite easy to chord

9:18 AM

haxfn said:
Change -> Delete+Insert
What keys?

9:18 AM

haxfn

9:18 AM

WJH

9:19 AM

I think we can try

Change -> Delete+Insert
fdll dflfdjjfdjjfdlfdlfdjfdlfdjdf
Me trying to chord f and d

chording for keys on the homerow would be very easy
And ergonomically speaking chording ought to be restricted to the homerow
You

haxfn

9:20 AM

WJH

9:21 AM

we might have to move v to homerow?
Another idea:
Delete + Copy = Cut

haxfn

9:21 AM

lets say imaginary insert menu is d

9:21 AM

then df

9:21 AM

fd df fd df df df df df fd fd fd
me trying chording

9:21 AM

df will open the "Change menu"

9:22 AM

1. Move Delete to f

WJH

WJH

9:23 AM

It's like playing piano now

9:24 AM

I think w fd or a fd is not very easy to execute though
EDITED

You

haxfn

9:25 AM

a f d

9:25 AM

WJH

9:34 AM

Riolku

9:46 AM

why isn't a fd ergonomic?

a f d is not bad, but a fd is hard

im kind of against anything that involves timeouts to heuristically detect the intent

haxfn

hm.. then we may solve this by adding a insert action in delete mol and a delete action in insert menu.

9:52 AM

so that both df and fd would work the same
by "this" in "solve this by" i mean combining actions to produce new actions, in this case creating Change with Insert without
gap + Delete One

9:53 AM

Riolku

9:54 AM

I just dont want to ever force holding two keys at once

9:54 AM

I propose the following principle of MoLs:
• Only one key is ever held
• While that key is held, the only keys that need to be pressed are in the other hand

9:55 AM

i dont think making fd = df is necessary at all

You, WJH

haxfn

9:56 AM

Riolku

9:58 AM

in the case of df or fd since Change would be a menu and not an MoL we would not need to hold two keys at once, only to tap
them once
sorry maybe i got scared by the topic title and previous discussion...?
You

haxfn

9:58 AM

Riolku said:
I propose the following principle of MoLs:
• Only one key is ever held
• While that key is held, the only keys that need to be pressed are in the other hand
i agree with the second point for ergonomics, i agree with the first but we should experiment with the first point, let me try to
make a point:

10:00 AM

but generally chording may also apply to MoL where we would need to hold the keys for the transiency of the
menu/submode. In such a case the concerns that you have raised apply.

Riolku

Riolku

10:02 AM

haxfn

10:03 AM

too many keys would be slow

10:04 AM

We can combine many actions without having to assign more keys with chording.

10:06 AM

maybe.

10:06 AM

so, if i am thinking right.. instead of taking many sequential keypresses which will be slow, chording might take less time.

10:07 AM

• Paste without gap and enter insert mode: (bu or bo) and then (f l) vs b f (unergonomic ik)
• Delete One and enter insert mode: v release-v f l vs tap df l

10:07 AM

i think currently even I prefer the State 4: unsatisfied but predictable

10:07 AM

i mean I prefer the exact control that comes with multiple sequential keypresses

10:08 AM

i can achieve Change with just v release-v ; for example

10:09 AM

I'll have to work on office stuff, SYL guys

10:11 AM

image.png

10:11 AM

I think beyond ergonomics theres a point where too many keys is just slow lol
Agree, this is a third dimension, the other two are ergonomics and consistency

image.png

10:11 AM

image.png

10:12 AM

Combining spells and stacking spells

10:13 AM

WJH

Combining actions in the same sense would be interesting. Chording is one way.

10:13 AM

Riolku

10:15 AM

Im not 100% against chording but im starting to agree with WJH that change should not be so many keys
You

I like change MoL but not change nested under delete, even though it does logically sound sensible

10:16 AM

You

WJH

• Delete One and enter insert mode: v release-v f l vs tap df l

10:33 AM

What does this mean?
What is tap df l ?

10:33 AM

haxfn

10:34 AM

WJH

10:36 AM

A key without a prefix is automatically assumed to be a keypress, a key with a release- prefix means its a release

10:36 AM

press and release d and f this opens a menu where l is Change without gap
Ok, I think from now on we can just use back-to-back letter sequences without spaces in between to mean chord, for
example, a b means a serial sequence of two key presses, but ab means a chord

MAY 24

haxfn

bringing up.
WJH

2:39 PM

