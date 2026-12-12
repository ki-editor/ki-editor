# Bounded selection

> Text extracted from a Zulip thread export (ki-editor org). Unedited.






🌱 Feature Add a description

🌱 Feature  Bounded selection

Search

Riolku

Idk what to call this feature. The idea is that we have a key that sets the "bounds". Bounds persist until some key resets them.
Then, movements respect the bounds.





JAN 15
6:09 AM

For example, a bounds s p selects the last word in the current line

WJH

6:16 AM

Because I had this idea before when I'm thinking about how to implement split selections

6:17 AM

Riolku

6:17 AM

lol

6:17 AM

I know what you mean

every time i have an idea WJH tells me "ah, right, i had this idea a year ago"
WJH, You

WJH

6:19 AM

But anyway let me continue on this topic

6:19 AM

Riolku

6:21 AM

WJH EDITED

6:21 AM

I guess because we are thinking in the same frequencies regarding these topics

maybe bound selection should be a menu
One problem that we have to solve is the keypress-wise economics (sorry for using such a convoluted term lol), basically,
how can we make it easy enough such that it becomes viable?
Currently, it takes at least two more keys, bound and unbound

Riolku

6:21 AM

menu maybe

6:21 AM

select last: bound a p
select until last: bound space a p

6:22 AM

select last already has / s lol... hm

6:23 AM

Maybe we are being too fancy

6:23 AM

WJH EDITED

6:24 AM

yeah its ass

Another use case for bounded selection would be to only want to navigate around search matches within a specific code
block
Say, I only want to select the foo in this fooer function

6:25 AM

Riolku

6:25 AM

i solve this with d n d right now

6:25 AM

search already respects search bounds doesnt it?

6:26 AM

WJH

6:26 AM

Riolku

6:26 AM

what is split selection

6:27 AM

WJH

6:27 AM

Or more accurately speaking, "Split current selection by the next <selection mode>"

6:27 AM

Riolku

6:27 AM

ooh!

Split selection by search, yes
or... does r n d respect search bounds?

r n d is a kind of split selection

thats r d isnt it

r n d is helix's s right

6:28 AM

WJH

6:28 AM

r <selection mode> = Split current selection by the <selection mode>

6:28 AM

Riolku

6:29 AM

i see what you mean now by split selection

6:30 AM

oh no

6:32 AM

why do i foresee us turning this into yet another MoL

6:32 AM

Riolku said:
r n d is helix's s right
Yes

doesnt r n d respect the current selection bounds?

You

WJH

6:33 AM

Riolku

6:35 AM

but it wont work because it requires both sok

6:35 AM

WJH

6:42 AM

Or how can it expand the set of possible modifications in Ki

6:43 AM

Riolku MOVED

10:25 AM

Riolku said:
why do i foresee us turning this into yet another MoL
You mean split selection?

i meant bounded

I'm still wondering how we can make it ergonomic

Is there ever a reason to use bound selection mode other than with line

WJH EDITED

10:25 AM

Riolku

10:25 AM

WJH MOVED

10:25 AM

Sounds like it so far

10:26 AM

Riolku

10:26 AM

WJH

10:29 AM

For bounded selection, I think the biggest problem now is needing to jump away from the current selection to select the
bounding selection, and then after that jumping back to the current selection
I think realistically the only cases we're complaining about are selecting until EOL right?
Riolku said:
Is there ever a reason to use bound selection mode other than with line
Syntax Node and Search

what about syntax node and search?
For example, if I want to search for foo inside this function:
fn zar() {
let x = foo();
let y = bar(foo());
return foo(0);
}

EDITED

And I want First/Last to move the First/Last of this function, I don't want to care about foo s outside of it

10:29 AM

Actually we might not need to jump back and forth, say if you want to delete the right-half of the current line:
1. Select current line ( a )
2. Set current selection as the boundary
3. Now any movements will be restricted within this boundary
Then we will have another action (possibly bound to the same key as "Set current selection as boundary") which removes
the boundary

10:31 AM

Riolku

I feel like as much as I'm a sucker for composability we might be over-engineering this for the narrow use cases it has

10:39 AM

WJH

WJH

10:41 AM

Riolku

10:42 AM

Perhaps the better generalization over "Delete until EOL" is neither bounded selection nor set-theoretic selection
perhaps not
WJH

This is interesting because vim and helix handle this well but ki has no great solutions, which feels silly. Meanwhile ki handles
other things helix and vim cant really express, plus ki makes various common actions much more convenient

10:49 AM

WJH

10:56 AM

Riolku

10:56 AM

and vim 'cheats'

10:57 AM

WJH

10:57 AM

Riolku EDITED

10:57 AM

WJH

10:57 AM

Riolku said:
what do you do to edit the trailing text on a line?
There's actually a cheat lol (I just remembered)

10:58 AM

But I don't really use it, it's alt+t in insert mode

10:58 AM

Riolku

10:58 AM

so much cheating

10:58 AM

WJH

10:59 AM

But anyway, in the spirit of Ki's composability, we ought to develop a general theory that can handle "Delete until EOL"
without mental gymnastics and uneconomical combos

11:00 AM

But tbf, Helix's solution for "Delete until EOL" is equally uneconomical as Ki's though
true.

But also I don't think I ever needed "Delete until EOL"
what do you do to edit the trailing text on a line?
Or have I developed coping mechanisms around that need?
EDITED

lol wtf

There's also alt+q to Delete until the start of line

MAR 23

haxfn

bringing up
WJH

9:27 PM

