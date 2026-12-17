# Re-evaluating keymap philosophy

> Text extracted from the Zulip topic 🎹 Keymap › Re-evaluating keymap philosophy (ki-editor org) through the Zulip API. Message text is unedited Zulip markdown. Times are UTC. Image links were made absolute, and three off-topic personal messages near the end were omitted. The first 91 messages were moved here from 🌀 General.

**WJH** · 2026-05-21 03:34 UTC

I thought we agreed that u/o no longer means fine movements?

**haxfn** · 2026-05-21 03:35 UTC

Line mode i/k does fine movements right?

**WJH** · 2026-05-21 03:35 UTC

Yes, but we no longer want to restrict how the movement works based on the categories of Fine vs Coarse

**haxfn** · 2026-05-21 03:35 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596617731):
```quote
I thought we agreed that u/o no longer means fine movements?
```

btw I do not remember this.

**haxfn** · 2026-05-21 03:36 UTC

I remember we had talked about u/o being effectively/functionally identical to i/k.

**haxfn** · 2026-05-21 03:36 UTC

but that u/o should still be fine movements and i/k is grid up/down movement.

**WJH** · 2026-05-21 03:36 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761-.F0.9F.8C.80-General/topic//near/596617890):
````quote
@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596617731):
```quote
I thought we agreed that u/o no longer means fine movements?
```

btw I do not remember this.
````

This is actually outlined in the @**Alice Alysia** blogpost

**haxfn** · 2026-05-21 03:37 UTC

:shrug:

**WJH** · 2026-05-21 03:37 UTC

> U/O = Prev/Next (Flexible)

**WJH** · 2026-05-21 03:37 UTC

u/o now means Flexible

**WJH** · 2026-05-21 03:38 UTC

> In practice, this means that in some modes, u/o will be used for bindings that are more granular than j/l currently are, but from time to time, we may instead make u/o move in a more pronounced way than j/l does.

**haxfn** · 2026-05-21 03:39 UTC

I don't know... sure it is in the blog, but I do not remember I agreeing for u/o to mean flexible prev/next.

**WJH** · 2026-05-21 03:39 UTC

I see, I probably did a bad job of conveying the message 💀

**haxfn** · 2026-05-21 03:40 UTC

Flexible is just Inconsistent in a trench coat.

**WJH** · 2026-05-21 03:40 UTC

I think we have to align on the keymap design philosophy first before we can discuss anything concrete

**WJH** · 2026-05-21 03:40 UTC

So we shall discuss about which part of the latest keymap design philosophy that you don’t agree

**haxfn** · 2026-05-21 03:41 UTC

Is the latest keymap design philosophy outlined in the blog?

**WJH** · 2026-05-21 03:42 UTC

Yes

**haxfn** · 2026-05-21 03:47 UTC

I disagree with this:
![image.png](https://ki-editor.zulipchat.com/user_uploads/80734/yNqL2MaSbCV838xEfvevKADD/image.png)

and I don't see the motivation:

Alysia's problem of beginners was resolved with i/k doing grid movement on line.

u/o behaving as flexible is a remnant of empty line movement

```spoiler because
of "developer's leverage" as in Hau uses it that's why it is there just like how Open mol is on g because many of users here including me use HRM
```

But I don't possibly see how this is a flexibility and not a seed for inconsistency.

**WJH** · 2026-05-21 03:48 UTC

It is a seed of inconsistency, no disagreement there

**WJH** · 2026-05-21 03:49 UTC

The main point of this philosophical change is that we should prioritise ergonomics over consistency, consistency is still highly valued, but when we place too much emphasis on it, it can hurt ergonomics

**haxfn** · 2026-05-21 03:51 UTC

Which change? Putting empty line movement on u/o?

**haxfn** · 2026-05-21 03:51 UTC

If so, that is more about economics than ergonomics.

**WJH** · 2026-05-21 03:51 UTC

Philosophical change, as in relaxing the restrictions or notions of all movements

**haxfn** · 2026-05-21 03:52 UTC

Here is where I disagree, right?:

We should definetly prioritise economics over consistency.

But we should not make things marginally more economical through heavy costs on consistency.

**WJH** · 2026-05-21 03:52 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761-.F0.9F.8C.80-General/topic//near/596619845):
```quote
If so, that is more about economics than ergonomics.
```

What’s the difference?

**WJH** · 2026-05-21 03:52 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761-.F0.9F.8C.80-General/topic//near/596619917):
```quote
Here is where I disagree, right?:
```

Yea, but why do you disagree? That is what I’m interested to understand :)

**haxfn** · 2026-05-21 03:54 UTC

Being economical does not mean we should develop the notion of allowing inconsistencies into a core philosophy.

**haxfn** · 2026-05-21 03:55 UTC

I disagree with the philosophy of heavily inconsistent flexibility.

**WJH** · 2026-05-21 03:56 UTC

Before that, do you disagree that placing too much emphasis on consistency hurts ergonomics?

**haxfn** · 2026-05-21 03:57 UTC

Yes, Flexibility is vital for not hurting ergonomics. We already have it at many places in our keymap: Remove the Cursor is on `hold-r n` so on `n` instead of `v` which is the key for delete but is very unergonomics.

But flexibility that is a doorway to changing a fundamental core concept of Ki: coarse/fine movement, is not something I allign with.

**WJH** · 2026-05-21 03:59 UTC

But why must the category be Coarse vs Fine?

**WJH** · 2026-05-21 03:59 UTC

Why do we need this categorisation at all?

**WJH** · 2026-05-21 03:59 UTC

It only seems inconsistent if we view it from a Coarse vs Fine lens right?

**haxfn** · 2026-05-21 04:04 UTC

We can discuss on why do we have coarse and fine selections question orthogonally.

But the point I am making is:

We have Coarse/Fine everywhere throughout Ki.
Why should we have it at all places except for this one place in line mode?

**haxfn** · 2026-05-21 04:05 UTC

Let me know if that makes sense?

**WJH** · 2026-05-21 04:08 UTC

Line selection mode is the first example of how the new keymap design philosophy would work, it will not be the last

**haxfn** · 2026-05-21 04:09 UTC

Q: What is the benefit in terms of ergonomics of making prev/next empty line movement? Is there an economical benefit?

**WJH** · 2026-05-21 04:10 UTC

Yes, because how else can a user navigate to empty lines? Is not moving to empty lines in the Line selection mode the most natural way?

**haxfn** · 2026-05-21 04:11 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596621878):
```quote
because how else can a user navigate to empty lines
```

Using Fine Prev/Next.

**haxfn** · 2026-05-21 04:12 UTC

Instead if you mean:

> How else can a user navigate to **only** empty lines

**haxfn** · 2026-05-21 04:12 UTC

Then that is resolved by Paragraph selection mode.

**haxfn** · 2026-05-21 04:13 UTC

So, does keeping Paragraph selection mode on `g` work for you?

**haxfn** · 2026-05-21 04:14 UTC

Would you want to try?

**haxfn** · 2026-05-21 04:14 UTC

I can cook up a PR.

**WJH** · 2026-05-21 04:14 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761-.F0.9F.8C.80-General/topic//near/596622178):
```quote
So, does keeping Paragraph selection mode on `g` work for you?
```

I think we need to resolve the disagreements on the keymap design philosophy first

**WJH** · 2026-05-21 04:15 UTC

Because if I’m not mistaken, this series of proposed changes are geared toward making the keymap align more with the notion of Fine/Coarse

**haxfn** · 2026-05-21 04:16 UTC

Sure.

That is right.

**haxfn** · 2026-05-21 04:16 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596622390):
```quote
keymap align more with the notion of Fine/Coarse
```

Make Line mode great again!

**haxfn** · 2026-05-21 04:19 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596621681):
```quote
Line selection mode is the first example of how the new keymap design philosophy would work, it will not be the last
```

So what do you mean?

Do you mean that the new philosophy will slowly remove the prev/next in all other selection modes and make keymap consistent and ergonomic?

or do you mean that the new philosophy will slowly keep changing the keymap where the keymap is optimised for ergonomics at the brutal cost of consistency?

**WJH** · 2026-05-21 04:21 UTC

It will slowly change for selection modes where notion of Fine vs Coarse doesn’t make sense, but not at the brutal cost of consistency, just a small cost

**haxfn** · 2026-05-21 04:21 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596622964):
```quote
It will slowly change for selection modes where notion of Fine vs Coarse doesn’t make sense
```

What do you mean?

**WJH** · 2026-05-21 04:22 UTC

For example, Fine vs Coarse doesn’t make sense for Char selection mode

**haxfn** · 2026-05-21 04:23 UTC

Why not, it does make sense: meaningful is anything other than whitespaces, insignificant is whitespaces

**haxfn** · 2026-05-21 04:24 UTC

coarse prev/next is to still be much more speedy.

**haxfn** · 2026-05-21 04:24 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596623041):
```quote
Fine vs Coarse doesn’t make sense for Char selection mode
```

Fine vs Coarse indeed make sense for Char selection mode, in fact I was jarred when u/o moves to first/last.

**haxfn** · 2026-05-21 04:26 UTC

In my honest opinion, if we move in this direction, Ki will not be consistent, but would be a bunch of optimised economic shortcuts which could only be learnt by giving a lot of time using and learning Ki.

**haxfn** · 2026-05-21 04:26 UTC

Do you agree/disagree?

**haxfn** · 2026-05-21 04:27 UTC

Ok: in char mode it goes to the first/last char of line.
Ok: in line mode it goes to the empty line after/before this para.

**haxfn** · 2026-05-21 04:28 UTC

:shrug:

**WJH** · 2026-05-21 04:28 UTC

Question, if we fixate the notion of u/o=Fine and j/l=Coarse

**WJH** · 2026-05-21 04:29 UTC

What kind of movements can you assign for Char selection mode such that the movements are ergonomic, and are commonly needed?

**WJH** · 2026-05-21 04:30 UTC

Because we can definitely try to come up with obscure movements that fits the Fine vs Coarse category, but then it begs the question, are we prioritising consistency or ergonomics?

**haxfn** · 2026-05-21 04:31 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596623873):
```quote
What kind of movements can you assign for Char selection mode such that the movements are ergonomic, and are commonly needed?
```

I don't understand what you are asking in this question. Are you asking how do we go to the first character of the line more economically?

**WJH** · 2026-05-21 04:31 UTC

For example, to make Char movements adhere the Fine/Coarse category, we can make j/l move to non-whitespaces character, u/o moves to all characters,

but would anyone need to actually move to non-whitespaces character? If not they will end up being forced to use u/o which is less ergonomic than j/l

**WJH** · 2026-05-21 04:32 UTC

What I mean is that, by having a rule too strict, we will end up hurting ergonomics in the name of dogmatic rules

**haxfn** · 2026-05-21 04:32 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596624081):
```quote
we can definitely try to come up with obscure movements that fits the Fine vs Coarse category
```

We don't come up with obscure *movements,*

we come up with `Meaningful, Insignificant, Meaningless` categorization

**WJH** · 2026-05-21 04:33 UTC

Based on your categorisation, can you suggest a set of Char movements that is both ergonomic and at the same time commonly used?

**haxfn** · 2026-05-21 04:34 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596624402):
```quote
but would anyone need to actually move to non-whitespaces character?
```

Ofcourse yes. If we remove u/o and shove it inside j/l it will make j/l movement slower. because most of the times I just want to skip over white spaces.

**haxfn** · 2026-05-21 04:36 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596624402):
```quote
but would anyone need to actually move to non-whitespaces character? If not they will end up being forced to use u/o which is less ergonomic than j/l
```

What do you mean. I don't understand this sentence.

**WJH** · 2026-05-21 04:36 UTC

I think we need to define the useful movements first, in this case, for Char selection mode, as a user, I would want to:
1) move to the first/last non-whitespace char of the current line
2) move to the first/last char of current line
3) move to the char left/right to the current char

**WJH** · 2026-05-21 04:37 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761-.F0.9F.8C.80-General/topic//near/596624884):
````quote
@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596624402):
```quote
but would anyone need to actually move to non-whitespaces character?
```

Ofcourse yes. If we remove u/o and shove it inside j/l it will make j/l movement slower. because most of the times I just want to skip over white spaces.
````

This begs the question, do we do this because these movements are useful, or because we want to observe the Fine/Course dogma?

**haxfn** · 2026-05-21 04:38 UTC

4) move to the char first/last non-whitespace char of the current syntax node
5) move to the char first/last non-whitespace char of the current word
6) move to the char first/last non-whitespace char of the current subword

**haxfn** · 2026-05-21 04:41 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596625215):
```quote
This begs the question, do we do this because these movements are useful, or because we want to observe the Fine/Course dogma?
```

Fine/Coarse based Movements decouples whitespace navigation with non-whitespace navigation.

Thus being extremely useful in reducing the number of times you need to press `l` to get to the next likely place which would most of the times be a meaningful non-whitespace.

for the rarer times you want to edit whitespaces, navigation to whitespaces is decoupled and moved to a slightly unergonomic location: u/o

**haxfn** · 2026-05-21 04:41 UTC

Therefore Fine/Coarse based movements are very useful.

**haxfn** · 2026-05-21 04:43 UTC

If what we want to replace Fine movement with is very Common movements.

**Then who decides what is common movements? Who decides wether on Char mode u/o is first character of line or first character of Word?**

Therefore I say:

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596623505):
```quote
optimised economic shortcuts which could only be learnt by giving a lot of time using and learning Ki.
```

Question: Do you agree/disagree?

**WJH** · 2026-05-21 04:44 UTC

But the char movements that you suggested don’t sound too useful, because I only want to move to all characters , I never want to skip whitespaces while in Char mode, because if I need speed, I would use Word or Subword, not Char

**haxfn** · 2026-05-21 04:45 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596625861):
```quote
I never want to skip whitespaces while in Char mode, because if I need speed, I would use Word or Subword, not Char
```

This seems to be true.

**WJH** · 2026-05-21 04:45 UTC

I agree that inconsistentencies will make learning harder

**WJH** · 2026-05-21 04:45 UTC

But again learnability was never one of Ki’s goals right? Ergonomic is

**WJH** · 2026-05-21 04:46 UTC

> then who decides…

This is a good point

**haxfn** · 2026-05-21 04:47 UTC

I thought combinatoric editor was the goal of Ki. Combinatoric is only possible if we avoid this exact thing: deciding common shortcuts and putting them on ergonomic and economic places.

Combinatoric needs consistency as fuel, otherwise learning the editor is not a combinatoric process rather a memorization and muscle memory process.

**haxfn** · 2026-05-21 04:49 UTC

learning ki editor will then be a choice:

Do I learn shortcuts that WJH likes,
or should I learn the shortcut that Archseer likes?

**WJH** · 2026-05-21 04:53 UTC

I’m kinda moved

**WJH** · 2026-05-21 04:53 UTC

Damn it, we need to reevaluate the keymap philosophy change

**WJH** · 2026-05-21 04:53 UTC

I agree that consistency is important

**haxfn** · 2026-05-21 04:54 UTC

I have hope that we will indeed find a middle ground that is a win win to both our perspectives.

**haxfn** · 2026-05-21 04:56 UTC

Question: If we discover ergonomical and economical alternative to movement to First char of line mode, and if we discover ergonomical and economical alternative to movement to empty lines, then, could we reconsider restoring Fine / Coarse to Char and Line trimmed?

**WJH** · 2026-05-21 04:57 UTC

I think we need a better category than Fine/Coarse

**haxfn** · 2026-05-21 04:58 UTC

@_**WJH|981010** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761/topic//near/596626990):
```quote
I think we need a better category than Fine/Coarse
```

I am also starting to develop that feeling.

**WJH** · 2026-05-21 04:58 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543761-.F0.9F.8C.80-General/topic//near/596626705):
```quote
I have hope that we will indeed find a middle ground that is a win win to both our perspectives.
```

Yes this is what I think we should move towards

**Notification Bot** · 2026-05-21 05:01 UTC

91 messages were moved here from #**🌀 General>** by @_**Vishal|981015**.

**WJH** · 2026-05-21 05:02 UTC

Let’s work toward a new keymap philosophy that has the best of both world

**haxfn** · 2026-05-21 05:03 UTC

:working_on_it:

**haxfn** · 2026-05-21 05:04 UTC

Under the constraints of limited keyspace and 10 human fingers.

**WJH** · 2026-05-21 05:04 UTC

We need to settle this before we update the keymap

**WJH** · 2026-05-21 05:35 UTC

What do you propose?

**Tamo** · 2026-05-21 08:53 UTC

Coming in late, but I’ve read everything and wanted to say that:

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759-.F0.9F.8E.B9-Keymap/topic/Re-evaluating.20keymap.20philosophy/near/596622049):
```quote
Then that is resolved by Paragraph selection mode.
```

This to me is still the worse ergonomic thing of ki. The paragraph mode should simply not exist if it’s only point is to replace ONE feature of the line mode and and we have 4 useless keys on the line mode.

**haxfn** · 2026-05-21 13:10 UTC

@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596671938):
```quote
replace ONE feature of the line mode
```

Empty line movement is not a derivable feature of the line mode.

**Tamo** · 2026-05-21 13:11 UTC

well when I started using ki it was and it was way way more ergonomic than what we have currently

**haxfn** · 2026-05-21 13:11 UTC

derivable meaning even if we put it on the u/o in qwerty, it isn't in Positional Coherence with u/o of other modes.

**haxfn** · 2026-05-21 13:12 UTC

@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596734003):
```quote
well when I started using ki
```

I am curious. When did you start using Ki. I'll try out a commit hash of a time around when you started to know what you mean.

**Tamo** · 2026-05-21 13:13 UTC

Ah yes, in that sense I agree. But I think it highlights very well one of the case where trying to follow the same rule everywhere harms the ergonomic.

**haxfn** · 2026-05-21 13:14 UTC

@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596671938):
```quote
and we have 4 useless keys on the line mode.
```

I would like to phrase it as 4 functionally repetitive motions that are "expected behaviour" given the primitives of fine prev/next and of grid up/down motion.

**Tamo** · 2026-05-21 13:14 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596734177):
````quote
@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596734003):
```quote
well when I started using ki
```

I am curious. When did you start using Ki. I'll try out a commit hash of a time around when you started to know what you mean.
````

huum I don't know, it was about 1.5 month ago.
At the time we could jump from one empty line to the next by pressing i/k.
And with u/o you could do other stuff that I forgot about

**haxfn** · 2026-05-21 13:15 UTC

@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596734476):
```quote
But I think it highlights very well one of the case where trying to follow the same rule everywhere harms the ergonomic.
```

In my opinion that is not what Paragraph Selection mode and the associated u/o in line mode highlights.

It highlights that different people have different motions that they consider economic.

**Tamo** · 2026-05-21 13:16 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596734744):
````quote
@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596671938):
```quote
and we have 4 useless keys on the line mode.
```

I would like to phrase it as 4 functionally repetitive motions that are "expected behaviour" given the primitives of fine prev/next and of grid up/down motion.
````

Yes but applying that behaviour to line means o, l and k will do the same thing right? Or did I miss something from the conv earlier?

**haxfn** · 2026-05-21 13:18 UTC

`l` and `k` won't do the same thing. You did not miss anything from earlier conv. `k` can navigate to empty lines but `l` never navigates to empty lines.

**haxfn** · 2026-05-21 13:19 UTC

`u/o` and `i/k` functionally do the same thing but it is expected behavior given the primitives of fine/coarse and of grid based up/down.

**Tamo** · 2026-05-21 13:19 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596735108):
````quote
@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596734476):
```quote
But I think it highlights very well one of the case where trying to follow the same rule everywhere harms the ergonomic.
```

In my opinion that is not what Paragraph Selection mode and the associated u/o in line mode highlights.

It highlights that different people have different motions that they consider economic.
````

Maybe I didn't use it enough, so just to make sure.
Am I right to say that the paragraph mode moves the same way as the empty line mode?
And if I want to "emulate" the paragraph mode from the line mode I just have to press "Extend" before moving to the next emty line?

**Tamo** · 2026-05-21 13:21 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596736119):
```quote
`u/o` and `i/k` functionally do the same thing but it is expected behavior given the primitives of fine/coarse and of grid based up/down.
```

well IMO that's bad, I would rather have useful stuff on the most accessible keys of the keyboard than nothing because it may harm the learning of the editor to newcomers.
And in that sense I guess that's why the proposition was to stop with the up/down and fine/coarse movements

**haxfn** · 2026-05-21 13:22 UTC

Empty line movement: empty lines, is slightly different than the meaningful selection of Paragraph selection mode: paragraph.

But even with extend the specific of fidelity of Paragraph mode cannot be achieved with line mode empty line motion:

you can selection the current paragraph, but what about if you want to navigate to the next paragraph. you exit extend mode, open extend mode again, move to the next empty line. whereas in paragraph selection mode you just hit the `l` aka do `>>` key

**haxfn** · 2026-05-21 13:24 UTC

@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596736903):
```quote
I would rather have useful stuff on the most accessible keys of the keyboard
```

What is useful depends on who you ask.

It is not about newcommer learning, it is about Ki being MinGen.

**haxfn** · 2026-05-21 13:26 UTC

![image.png](https://ki-editor.zulipchat.com/user_uploads/80734/A1e93WuBfTGDjEZaN34hL6WX/image.png)

**Tamo** · 2026-05-21 13:26 UTC

> What is useful depends on who you ask.

In anyway, I don't see how duplicating an action can be "more useful" than having different actions

**haxfn** · 2026-05-21 13:27 UTC

@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596738131):
```quote
> What is useful depends on who you ask.

In anyway, I don't see how duplicating an action can be "more useful" than having different actions
```

Duplicating an action is not more useful than having different actions.

**Tamo** · 2026-05-21 13:27 UTC

yeah it's less useful for sure, that's why I would rather make an exception to the rule and get something useful :sweat_smile:

**Tamo** · 2026-05-21 13:28 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596738085):
```quote
![image.png](https://ki-editor.zulipchat.com/user_uploads/80734/A1e93WuBfTGDjEZaN34hL6WX/image.png)
```

I'm not against that, I just think it doesn't make sense to purposefully duplicates actions on the most important keys when the rules are simply not applicable because they mean the same thing in this context

**haxfn** · 2026-05-21 13:29 UTC

@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596738922):
```quote
it doesn't make sense to purposefully duplicates actions
```

We are not purposefully duplicating actions.

**haxfn** · 2026-05-21 13:30 UTC

@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596738922):
```quote
when the rules are simply not applicable because they mean the same thing in this context
```

If the rules produce the same action, we can think about changing-the-rule, but making an exception to the rule is not changing-the-rule

**haxfn** · 2026-05-21 13:31 UTC

@**Irevoire** Question: is paragraph navigation in equal fidelity to empty line navigation? Don't take into account the ergonomics for now, just think about once you are in paragraph selection mode or line selection mode, is empty line navigation the same as paragraph navigation or is it different?

**haxfn** · 2026-05-21 13:31 UTC

I'll be afk

**Tamo** · 2026-05-21 13:34 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596739718):
```quote
@**Irevoire** Question: is paragraph navigation in equal fidelity to empty line navigation? Don't take into account the ergonomics for now, just think about once you are in paragraph selection mode or line selection mode, is empty line navigation the same as paragraph navigation or is it different?
```

To me yes, maybe sometimes it select an extra empty line or not, I don't know but that's usually fixed by the formatter right away. I really tried to uses the paragraph mode, especially since I lost the ability to use the empty line navigation mode because `o` is my dead key.
I didn't see any benefits to using this mode. I was making the exact same thing but with extra boring steps and at some point I just stopped using it in favor of "Scroll up/down" (which is often worse than paragraph mode, but save keys)

**Tamo** · 2026-05-21 13:37 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596739451):
````quote
@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596738922):
```quote
when the rules are simply not applicable because they mean the same thing in this context
```

If the rules produce the same action, we can think about changing-the-rule, but making an exception to the rule is not changing-the-rule
````

Well I believe that was the proposition of alysia but you're against it :sweat_smile:
I personally don't care much about the naming of the thing, I just want my editor to be easy and quick to use.
And I think the movement mode are very important to get right because that's not something we'll be able to remap later once ki is made configurable. If it's bad it'll be bad for everyone for ever :sob:

**haxfn** · 2026-05-21 14:09 UTC

@_**Irevoire|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596741299):
```quote
Vishal [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596739451):

> Irevoire [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596738922):
>
> > when the rules are simply not applicable because they mean the same thing in this context
>
> If the rules produce the same action, we can think about changing-the-rule, but making an exception to the rule is not changing-the-rule

Well I believe that was the proposition of alysia
```

How so?

iirc alysia had suggested we make fine prev/next to be i/k instead of u/o. Which I disagreed because fine prev/next is there in word mode and making fine prev/next to be u/o does not make sense in word mode because i/k in word mode already does grid based movement.

if that is not what alysia had suggested surely she was suggesting we make i/k fine/prev next exclusively for line mode, which is not changing-the-rules rather it is creating-an-exception.

**Tamo** · 2026-05-21 14:11 UTC

ah, my understanding was that she proposed to get rid of this whole terminology of prev/next/coarse/fine/up/down so we would get the freedom to do whatever specific stuff we need for each selection mode

**haxfn** · 2026-05-21 14:14 UTC

In my opinion, getting rid of the prev/next/coarse was indeed a change-of-rule :) but that change of rule resulted not in a rule but in flexibility as a rule, i.e "there is one rule that there are no rules" kind of thing :)

**haxfn** · 2026-05-21 14:16 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596751369):
```quote
getting rid of the prev/next/coarse was indeed a change-of-rule :)
```

I did not look at introduction of flexibility, as being a rule, as I felt it is a seed of inconsistencies.

But maybe I should take some more time to review that belief.

Min Gen as written in the Docs of Ki in Core Concepts:
> Ki has a small core set of orthogonal, well-tested features, but each of these is as general and composable as possible, such **that we do not need specialized keybindings/actions.**

**Tamo** · 2026-05-21 14:16 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596751369):
```quote
In my opinion, getting rid of the prev/next/coarse was indeed a change-of-rule :) but that change of rule resulted not in a rule but in flexibility as a rule, i.e "there is one rule that there are no rules" kind of thing :)
```

Yep definitely, but I think it makes sense to have no rule when talking about movement.
Kinda like there are exceptions in most languages on the most common verbs. You remove the semantics of the movement keys and redefine them depending on the context

**Exidex** · 2026-05-21 15:03 UTC

i didn't read the entire conversation but up/down/left/right/previous/next with next/previous being just alternative for left/right with difference depending on ergonomics of specific contexts is how it always was for me

**WJH** · 2026-05-21 23:53 UTC

@_**Tamo|1045485** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/596750299):
```quote
ah, my understanding was that she proposed to get rid of this whole terminology of prev/next/coarse/fine/up/down so we would get the freedom to do whatever specific stuff we need for each selection mode
```

I agree to this idea, because essentially having very similar movements to fit the current notions of movements is a waste of keybinding slots.

But at the same time, I also agree that disregarding all movement notions can result in incoherence and surprising behavior.

So my suggestion is that, instead of redefining u/o from Fine movement to Flexible movement (as proposed by @**Alice Alysia**), we need something in between, so that it's not too free to the point where we can bind u/o to any movements, even if they are wildly incoherent, but also not too strict to the point where we are forced to waste keybinding spaces for similar movements

**WJH** · 2026-05-22 00:00 UTC

@**Riolku** feel free to provide your inputs if you have any :laughing:

**Riolku** · 2026-05-22 00:02 UTC

i am aligned with Exidex

**Riolku** · 2026-05-22 00:03 UTC

overall i dont really mind if u/o do different things from j/l

**WJH** · 2026-05-22 00:04 UTC

Would you mind if u/o doesn't seem to adhere to any sort of rules across different selection modes? For example, u/o moves to the first/last non-whitespace char in Char selection mode, but moves to the previous/next non-whitespace word in Word selection mode

**Riolku** · 2026-05-22 00:05 UTC

sounds great

**WJH** · 2026-05-22 00:10 UTC

Ok so essentially you are aligned with the keymap design philosophy outlined by Alice?

**Riolku** · 2026-05-22 00:34 UTC

errr could you link me to that or summarize

**WJH** · 2026-05-22 00:40 UTC

https://ki-editor.org/blog/loosening-definitions

**Tamo** · 2026-05-22 10:15 UTC

I wonder if instead of trying to define the semantic of the movement key, like, right vs fine right.
We instead defined the movement by its usage frequency.
In line mode for example we could say that we think, the most common operation is going to the next line. So that would be on « >> ». Then the second most common operation is going to the next empty line, that would be « v », and finally it’s going to the next line including empty line and that would be « > ».
In the end it gives the same keymap except we’re only thinking in terms of « what should be the most accessible »

**Tamo** · 2026-05-22 10:16 UTC

That makes me think of when I changed my keyboard keymap from qwerty to bepo and then ergol.
You can guess most of the keys just by knowing which keys on the keyboard are considered the most accessible, and which letter are the most used in the language it’s targeting

**WJH** · 2026-05-22 23:30 UTC

Good point

**WJH** · 2026-05-22 23:31 UTC

This is actually why j/l in Word selection mode skips symbols, because I think that’s the most common operation

**WJH** · 2026-05-22 23:32 UTC

Now the question is, how do we objectively define what’s the most common operation?

**WJH** · 2026-05-22 23:34 UTC

@**Vishal** so what do you think of this new philosophy, where:
1) j/l = most common useful movement
2) i/k = 2nd most common useful movement
3) u/o = 3rd

**Riolku** · 2026-05-23 00:04 UTC

im in favour

**Riolku** · 2026-05-23 00:04 UTC

I think we should bias towards keeping the arrow key meanings of ijkl when possible

**Riolku** · 2026-05-23 00:04 UTC

like i/k in char mode shouldnt be "last char of line"

**WJH** · 2026-05-23 02:45 UTC

The more I think about it, @**Tamo**'s proposal seems to be the **middle ground** that we are looking for:
(1) It's not too flexible to the point where the keymap design feels chaotic and incoherent
(2) It's not too rigid to the point where we are forced to sacrifice ergonomics to fit the rule

Also, it actually maps quite well to certain existing keymap, for example, the Syntax Node keymap is already adhering to this philosophy, where:
(A) Most common = named sibiling node movements
(B) 2nd most common = expand/shrink selection
(C) 3rd most common = sibling node movements that doesn't skip anonymous nodes (like `,`)

**haxfn** · 2026-05-23 03:06 UTC

I agree with @**Tamo** 's phrasing.

**WJH** · 2026-05-23 03:10 UTC

So should we go with this usage-based keymap philosophy?

**haxfn** · 2026-05-23 03:33 UTC

Sure we should go ahead. IMO Tamo's phrasing is already very much there throughout seleciton modes, in fact Prev/Next seems to be a constrained version of Tamo's phrasing.

**WJH** · 2026-05-24 22:34 UTC

My first proposal for Line selection mode:
1) j/l = line movements
2) i/k = empty lines movement
3) u/o = nearest dedented line above / nearest indented line below

**WJH** · 2026-05-24 22:35 UTC

Any comments guys ? 🤣

**Tamo** · 2026-05-24 23:02 UTC

Oh I never thought of 3.
I wonder how useful it is but yes I agree with that.
At least I would be curious to try it 👀

**WJH** · 2026-05-24 23:02 UTC

(3) is basically u=parent-lines

**WJH** · 2026-05-24 23:03 UTC

@**Vishal** please let us know what you think!

**haxfn** · 2026-05-25 10:12 UTC

I am cool with this, I would really like parent/child being economical to use.

**haxfn** · 2026-05-25 10:13 UTC

Looking forward to these changes!

**haxfn** · 2026-05-25 10:14 UTC

Now that you've mentioned parent movement it would be such a quality of life economic.

**WJH** · 2026-05-25 12:04 UTC

Nice! But I think @**Alice Alysia** might not be happy with this change (since it makes i/k potentially disorienting again :skull:)

**haxfn** · 2026-05-25 14:16 UTC

Which is more frequent parent line or empty line for yall?

For me parent line would be more frequent

**Tamo** · 2026-05-25 14:17 UTC

Definitely empty line for me.
I use parent line slightly more when navigating code I don’t know. But once I have a vague idea of what I’m doing it’s empty line

**WJH** · 2026-05-25 23:21 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/597540932):
```quote
Which is more frequent parent line or empty line for yall?

For me parent line would be more frequent
```

Empty line for me

**haxfn** · 2026-05-26 01:23 UTC

@_**Riolku|1008691** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759-.F0.9F.8E.B9-Keymap/topic/Re-evaluating.20keymap.20philosophy/near/597182826):
```quote
I think we should bias towards keeping the arrow key meanings of ijkl when possible
```

@**WJH** what about this? This is Grid based movement meaning of i/k

**WJH** · 2026-05-26 02:23 UTC

Yes I agree with keeping i/k as following a vertical movement if possible

**haxfn** · 2026-05-26 02:24 UTC

So how do we proceed?

**haxfn** · 2026-05-26 02:25 UTC

I feel like we could put these faster motions on Shift layer

**haxfn** · 2026-05-26 02:26 UTC

I mean, frequent motions.

**haxfn** · 2026-05-26 02:27 UTC

Wouldn't Putting grid movement on i/k break the WIP keymap philosophy?

**WJH** · 2026-05-26 02:57 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759-.F0.9F.8E.B9-Keymap/topic/Re-evaluating.20keymap.20philosophy/near/597719767):
```quote
Wouldn't Putting grid movement on i/k break the WIP keymap philosophy?
```

By WIP do you mean frequency?

Kind of, but idk if it’s good or bad to go that far

**haxfn** · 2026-05-26 03:38 UTC

The keymap philosophy in question is Work In Progress, so that is what I mean by WIP

**WJH** · 2026-05-26 03:47 UTC

Right

**WJH** · 2026-05-26 03:48 UTC

Ok so what do you think? Should we keep i/k=vertical or i/k=second most common?

**haxfn** · 2026-05-26 04:30 UTC

I steongly think we should keep,

i/k to be vertical in line, just as in word mode.

But this breaks the principle of frequency based actions.

**WJH** · 2026-05-26 04:50 UTC

Let’s make i/k an exception

**WJH** · 2026-05-26 04:50 UTC

Just like how y/p also means first/last

**WJH** · 2026-05-26 04:50 UTC

So there are two categories of keys:
1: u o j l = based on frequency
2: y p i k = based on meaning

**WJH** · 2026-05-26 04:51 UTC

Is this good?

**haxfn** · 2026-05-26 04:53 UTC

Sure.

**haxfn** · 2026-05-26 04:58 UTC

One thing I want to note here is that although I first found coarse prev/next frustrating when I first encountered Ki, I slowly started to like it: it reduced hitting left/right again and again.

New users find it frustrating because of the off times when you want to navigate to a meaningless selection you have to think and plan before you are able to say navigate to the comma.

The way coarse and fine worked together ensured provably that non meaningless elements of a selection mode are always easily accessible.

Whatever set of movements we come up with for each mode, we have to be careful of the underlying problem:

By accidental design may we not make it impossible or unergonomic to navigate to otherwise common selections.

**WJH** · 2026-05-26 08:09 UTC

So do you mean you still want to revive the Fine/Coarse categorisation?

**haxfn** · 2026-05-26 10:09 UTC

No no, Why did you infer this.. All I am saying is for example:

In line mode of we go by one of the good matches to the "frequency principle" (1st most frequent goes on j/l, etc) i.e if we go by j/l coarse up/down, i/k "next" empty line, u/o empty line.

Then it will become hard for someone to do the following:

Start at Foo and end up at third empty line.

Bar
empty line
Hello
empty line
empty line
empty line
Foo
empty line

**WJH** · 2026-05-26 10:13 UTC

What if j/l doesn’t skip empty lines?

**haxfn** · 2026-05-26 10:14 UTC

Then the problem I was outlining, gets resolved.

**haxfn** · 2026-05-26 10:14 UTC

Of course at a cost of slower motion.

**WJH** · 2026-05-26 10:15 UTC

So should we go with:
j/l = lines (no skipping)
i/k = empty lines
u/o = parent lines

?

**Alice Alysia** · 2026-06-04 02:05 UTC

but I really like the current setup for line mode...

**Alice Alysia** · 2026-06-04 02:06 UTC

it's really sensinle and easy to understand, and I like that if I'm trying to quickly scroll through lines one by one I can klklklklkl

**Alice Alysia** · 2026-06-04 02:08 UTC

@_**Vishal|981015** [said](https://ki-editor.zulipchat.com/#narrow/channel/543759/topic/Re-evaluating.20keymap.20philosophy/near/597540932):
```quote
Which is more frequent parent line or empty line for yall?

For me parent line would be more frequent
```

empty is more frequent for me, but when in node mode parent node is more frequent. Given, I tend to use empty line more than I use page up or page down.

**Alice Alysia** · 2026-06-04 04:09 UTC

Given, it's not like it's a big deal atm. I think that the goal rn should be more to make key bindings configurable. Previously I said I preferred less configuration, but reading another thread alongside this one is making me wonder if keybinds are where we should make an exception to that rule. Maybe we can simplify it by seperating the config files (e.g. bindings.toml, languages.json, scripts, ki.yaml)

**WJH** · 2026-06-04 05:34 UTC

Agree on the keybinding customisation part, @**Tamo** are you still working on it? 😆

*[Three off-topic personal messages omitted.]*

**WJH** · 2026-06-04 09:56 UTC

Do you have a branch that is half-baked?

**Tamo** · 2026-06-04 14:38 UTC

I started trying out stuff on this branch https://github.com/irevoire/ki-editor
But tbh it’s not yet an « half-backed » PR but more a « fuck around and didn’t find out yet »

**Tamo** · 2026-06-04 14:40 UTC

I was just trying to change some types and see which other part of the codebase where impacted. I’ve not made sense yet of what is used for what and how everything works together
