# Idea_ Command to go line up and down when in node selection

> Text extracted from a Zulip thread export (ki-editor org). Unedited.






🌱 Feature Add a description

🌱 Feature  Idea: Command to go line up and down when in node selection

Search

rofrol

So when I am in node selection, I can press some key to go to some node below line or above line.





APR 4
11:27 AM

This could preserve node level as in current selection.
With this command I would not have to switch to line selection or use jump.

haxfn

3:17 PM

rofrol

4:10 PM

Could you give an example, I don't fully get it.
For example there is json object. You are on second key inside first key. Level 1.2.
You want to go to level 2.2 just by some down command.
And some other command that just go down to character below.

4:11 PM

Another example. In vim going down with j will go to next line. But if you have wrapped lines, if you want to go down
character below, you press gj .

4:13 PM

WJH

5:36 PM

I feel like I understand a little, but still I think we need more context

5:36 PM

rofrol EDITED

5:43 PM

@rofrol Would you mind to explain further with some JSON code?

Let's say we have this javascript code:
var testArr = [
{
data: 2017,
result: "13.09.2017",
},
{
data: 2016,
result: "12.09.2016",
},
];

I am on 2017 . To go to 2016 , I have to switch to LINE selection, go to line with 2016 , switch to NODE selection and go down
two times with k and move right with l .
Or use jump m .
What if I want to go down to same node level?
And another command like in vim gj to move character below. In Ki there could be some modifier that pressing it and then k
will switch to CHAR selection and I can freely move by character. Releasing modifier will go back to previous selection mode.

WJH

5:45 PM

This is currently not available though, but @haxfn and I had discuss it before

5:45 PM

rofrol

5:45 PM

I see, I think I know what you mean, you want "cousin node navigation"

Yes.

Also sometimes when I switch to LINE selection, I forget to switch to NODE selection.
Or I forget to switch to LINE selection and press k which goes to some other node, then I have to press q u to go back.
cousin node navigation but also another command modifier like in vim gj , gk to go character below.

5:46 PM

WJH

5:57 PM

As it takes only 3 keys

5:57 PM

rofrol

6:01 PM

haxfn

6:02 PM

For the time being, I would suggest just using jump

Sure. I use it.
rofrol said:

In Ki there could be some modifier that pressing it and then k will switch to CHAR selection and I can freely move by
character. Releasing modifier will go back to previous selection mode.
Yes there are similar ideas floating around. I can link a few topics if you want.
rofrol

rofrol

6:02 PM

haxfn

6:03 PM

Please link
Finding them.






🌱 Feature > Bounded selection
🌱 Feature > Feature: Last in X
🌱 Feature > Selection modes MoL
🎹 Keymap > Chording
🎹 Keymap > Gap Selection Mode

6:11 PM

rofrol

I love zulip

search.

6:12 PM

WJH, Apoorva Pendse

Rather: Zulip making convos into topics make finding easier.

6:13 PM
APR 10

haxfn

8:19 AM

@Riolku found them topics
MAY 23

haxfn

8:59 AM

My understanding is that you want a way to quickly move in line selection mode, but land back in Node without having to
remember to manually switch back to node mode?

9:00 AM

rofrol said in # Keymap > Idea: Keyspace for more selection modes by pressing two once:
Alice Alysia said:
selection MoLs are a way to quickly move the cursor(s) without switching selection modes (e.g. from node mode, press
a+i to move 1 line up, re-engaging node mode upon releasing a, landing you in the parent or previous node)
Is it similar to  Feature > Idea: Command to go line up and down when in node selection?

9:01 AM

rofrol

10:12 AM

I find nide selection quite valuable to navigate semantically, but sometimes I want quickly go to previous line etc. Something
like jump.

10:14 AM

haxfn

10:16 AM

I think this is a cool idea.

10:17 AM

Jump is by line, but on landing, we are back in node selection right?

10:17 AM

rofrol

10:19 AM

@rofrol What is the TLDR of this topic?

🎹

🌱

Yes
EDITED

rofrol said:
Something like Line Jump.
very interesting

Yes

