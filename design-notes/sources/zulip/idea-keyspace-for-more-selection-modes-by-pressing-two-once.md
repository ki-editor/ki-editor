# Idea_ Keyspace for more selection modes by pressing two once

> Text extracted from a Zulip thread export (ki-editor org). Unedited.






🎹 Keymap Let ideas come to us from all directions so that we may harmonize Ergonomics …
🎹 Keymap  Idea: Keyspace for more selection modes by pressing two once

Search

haxfn

If we could have more selection modes, we could accomodate many cool new ideas.





APR 12
7:51 PM

It becomes important to think about ideas to increase keyspace for new selection modes.
One of such ideas is this current topic:
suppose I want a new seleciton mode: Paragraph selection mode.
We do not have keyspace to put it anywhere currently.
How about:
ad (where one is pressed while other is down)

will put us into a new selection mode: paragraph selection mode.

WJH
haxfn said:

7:56 PM

ad (where one is pressed while other is down)
If I'm not mistaken, is this related to your earlier suggestions of Selection Modes MoL?

haxfn

7:57 PM

I need to explain selection modes mol as well.

7:58 PM

that is pending.

7:58 PM

I'll do that in another topic

7:58 PM

Let me know what you think about this idea.

7:59 PM

My initial thought is: it might be hard to press ad together.

8:00 PM

But thinking a bit more I feel it is not hard to press ad where one is pressed while other was held.

8:01 PM

WJH

8:07 PM

haxfn

8:13 PM

WJH

8:18 PM

haxfn

8:28 PM

That is correct.

8:29 PM

WJH said:
haxfn said:
if ad is the trigger
If ad is effectively an MoL under the hood, we would have RTD issues, because user will press other movement keys
immediately, say, l after pressing a

8:30 PM

That is bad news.

8:30 PM

Maybe for now can we create a new menu in space menu for new selection modes?

8:30 PM

You had a similar suggestion Hau, iirc sometime ago.

8:30 PM

space <trigger> a for paragraph selecition mode

8:31 PM

space <trigger> a l is I think on par or even better with a i

8:32 PM

No it is unrelated.

Wait, how is ad different from hold-a d release-a ?
I do not think it is different. in fact, hold-a d release-a is same as hold-d a release-d as per this idea.
So if we look at the implementation details, ad would mean both a and d becomes an MoL right?
Yes.

because l is on the homerow

WJH
haxfn said:
You had a similar suggestion Hau, iirc sometime ago.

8:32 PM

Yes

Notification Bot 

2 messages were moved from this topic to 
haxfn .

🎹 Keymap > Idea: New idea for more keyspace for new selection modes by

8:35 PM

haxfn

8:35 PM

Exidex

8:44 PM

@Exidex do you have any comments about ad idea?

I am also worried about RTD
You

You

Riolku

9:13 PM

our keybind handling code is complicated enough

9:13 PM

and yeah, RTD

9:13 PM

like i said in the other thread infrequent selection modes are perfect candidates for shift layer

9:13 PM

I am not in favour of chording

APR 15

Alice Alysia
haxfn said:

7:10 AM

Exidex do you have any comments about ad idea?
I personally quite like the a+d idea, but minding the desire for more modes, and the codebase complexity concerns, I propose
merging both your ideas @haxfn

If I understand your intent, selection MoLs are a way to quickly move the cursor(s) without switching selection modes (e.g.
from node mode, press a+i to move 1 line up, re-engaging node mode upon releasing a, landing you in the parent or previous
node)
This leaves the base row (nm,./) unbound, which we can use to store an extra 5 modes.
In other words, press a+n to enter paragraph mode.

haxfn

7:43 AM

Let me correct:
We would hit n followed by hit z to enter the paragraph selection mode.
a+d idea in this topic is different from selection modes mol idea: a major difference is assymetry: a+d is same as d+a in the
current idea. But a+d is different from d+a in selection modes mol.

WJH

7:44 AM

rofrol EDITED

8:31 AM

Alice Alysia said:
This leaves the base row (nm,./) unbound, which we can use to store an extra 5 modes.
How would selection MoLs leave (nm,./) unbound?
Alice Alysia said:
selection MoLs are a way to quickly move the cursor(s) without switching selection modes (e.g. from node mode, press a+i
to move 1 line up, re-engaging node mode upon releasing a, landing you in the parent or previous node)
Is it similar to  Feature > Idea: Command to go line up and down when in node selection?

🌱

Alice Alysia

8:47 AM

haxfn said:
Let me correct:

9:03 AM

WJH said:
Alice Alysia said:
This leaves the base row (nm,./) unbound, which we can use to store an extra 5 modes.
How would selection MoLs leave (nm,./) unbound?
While in the selection mol I mean (i.e. tapping n = local find, holding a+n = switch to paragraph mode)

We would hit n followed by hit z to enter the paragraph selection mode.
a+d idea in this topic is different from selection modes mol idea: a major difference is assymetry: a+d is same as d+a in the
current idea. But a+d is different from d+a in selection modes mol.

I know, and understand this, sorry if my suggestion is unclear.
My thought process was that if binding a+d/d+a isn't possible without introducing technical debt or refactoring the already
complex input system, we can instead set up the selection MoL system and reserve non-movement right handed keys for
selection mode switching.
It may not be as elegant a solution, but it gives us ~20 free bindings to assign new selection modes to, while adding a
previously requested feature

haxfn

Alice Alysia said:
we can instead set up the selection MoL system and reserve non-movement right handed keys for selection mode
switching.
Could you give example ?

APR 16

8:25 AM

