# Selection modes MoL

> Text extracted from a Zulip thread export (ki-editor org). Unedited.






🌱 Feature Add a description

🌱 Feature  Selection modes MoL

Search

Riolku

Half baked idea to have selection modes be a MoL





JAN 16
5:19 AM

"temporary" selection mode. Primary use case is with char. Proposal:
u = shrink selection left by <selection>
o = shrink selection righy by <selection>
j = expand selection left by <selection>
l = expand selection right by <selection>

Reason: expanding selections is more common than shrinking (maybe).
Example:
[foo]()

then char l l release-char gives [foo()]

WJH

5:22 AM

Comparison (assuming the same example):
(A) Using extend:

5:24 AM

Interesting

/ g q l l

(B) Using selection modes MoL
hold-q l l release-q

I believe this is related to 

🌱 Feature > Feature: Last in X

5:24 AM

Riolku

5:25 AM

WJH

5:25 AM

Riolku

5:27 AM

WJH

5:27 AM

hm? how
If we can somehow get rid of needing to use / , then both methods would be almost equally economic
right

I think expanding leftward is almost equally economic, assuming we have ()foo , and our current selection is foo , and we
want to select ()foo .
(A) Extend:
g q j j

(B)
hold-q j j release-q

Riolku

5:28 AM

meaning 'last word of current selection' instead of default which is first

5:28 AM

WJH

5:29 AM

Riolku

5:34 AM

hm nevermind my idea doesnt work

5:35 AM

it doesnt compose into "delete until EOL"

5:35 AM

haxfn

6:47 AM

so the functionality of g <select a selection mode> motion is reversed, <select a selection mode (hold)> g motion

6:48 AM

i do not see imediately why i would want to hold it, i.e why choose first option over the latter above.

6:49 AM

We could throw in s p release-s into this MoL

Question: wouldn't that be the same as / s ?
yes

interesting idea!

APR 15

haxfn

bringing up

7:45 AM

WJH
EDITED

haxfn said:

Feature > Bounded selection
Feature > Feature: Last in X

Feature > Selection modes MoL

Keymap > Chording

Keymap > Gap Selection Mode



🌱
🌱
🌱
🎹
🎹
🌱 Feature > Easier Extend till Last/First on hierarchies

7:45 AM

7:51 AM

btw this must be a zulip bug as the first three topics are not getting linked. @Apoorva Pendse

7:52 AM

never mind, actually it was not a bug. the icon in the topic name was different

7:55 AM

Apoorva Pendse, You

