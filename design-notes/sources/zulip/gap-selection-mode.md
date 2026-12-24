# Gap Selection Mode

> Text extracted from a Zulip thread export (ki-editor org). Unedited.






🎹 Keymap Let ideas come to us from all directions so that we may harmonize Ergonomics …
🎹 Keymap  Gap Selection Mode

Search

Riolku MOVED





DEC 26, 2025
9:58 AM

I feel pretty strongly that delete as a submode isn't a good solution. Submodes are great for extend and multi cursor, but I
feel like something as fundamental as delete should be easier: I almost always delete only one item, the current selection.
However, the problem that delete mode is trying to solve is real. You can see it with vim cw vs dw , and helix doesnt try to
solve the problem at all and it shows: manually fixing up gaps is common.
Manually fixing up gaps isnt great for ki because small character fixups are more arduous.
My proposal is, in short: gap selection modes. What this means is that for, say, syntax node, instead of the selectable chunks
being [func] [main]([int] [x]) they should be [func ][main(][int ][x)] .
The argument for making this a selection mode is because delete and change become much more obvious now. And
furthermore, I argue that they should become a single key. I feel quite strongly about delete being a single keypress.
MOVED

I additionally propose that "raising" selection modes be its own keybind. That means that going from node -> node gap is the
same bind as word -> word gap

9:59 AM

MOVED

An additional requirement of this proposal is swapping gap side

10:10 AM

WJH MOVED

11:59 AM

Question, does v v solves your problem or is it too tedious?
MOVED

Also, just one issue that I have had with this concept is that sometimes the gap needs to be “leading” instead of “trailing”,
especially when the selection to be deleted is that last selection.

12:09 PM

For example,
foo(bar, spam, baz)

Suppose I wanted to delete the last argument, the selection should contains leading gap, like this:
foo(bar, spam[, baz])

This entails that gapped selection modes is directional, and we will need extra keybinding (or potentially reusing / ) to
change the gap direction

haxfn EDITED

2:41 PM

[func ][main(][int ][x)] .

this feels exactly like Expand Selection Action . Now that you mention it @Riolku :
Making the Expand Selection Action into a selection mode seems a nice generalisation: @WJH I dislike in Expand
Selection Action that it gets "stuck".


🌱 Feature > Expand Selection Action

Jasper Woudenberg MOVED

2:42 PM

I initially had a similar response when the delete sub-mode feature landed of really disliking needing several keypresses to
delete, but it has since grown on me. The combination of delete+direction to indicate whether I want to delete just the item
or also include a gap on either side I have grown to like a lot. I do often delete only a single thing, so I think most of the
benefits in the change for me was in the introduction of the menu rather then the submode.
MOVED

For contrast, in Vim you do have single-press-delete on x, but I don't think I used it that much and more often did things like
dw or dd .

2:44 PM

haxfn

2:53 PM

Jasper Woudenberg said:
indicate whether I want to delete just the item or also include a gap on either side
Why I like delete submode is related to this:

Deleting a single selection previously, changed your selection to the next selection.
for example foo bar, [hello] world pressing v would do foo bar, [world] as a default
and / v did foo [bar] world
In delete submode, the user effectively updates selection by using Core Movements, and deletes the selection and everything
in the way to the next selection.
To be more clear, I like this aspect of delete submode where the selection gets updated in a user-deterministic way.
Delete submode combines three things: v V (delete with or without gaps), v & / v (Delte forwards/backwards) into the
existing primitive of Core Movements very naturally.

haxfn said:

2:55 PM

[func ][main(][int ][x)] .
this feels exactly like Expand Selection Action .
@Riolku let me know if this seems true to you?

WJH said:
This entails that gapped selection modes is directional, and we will need extra key binding (or potentially reusing / ) to
change the gap direction
Very impressive observation @WJH .

3:02 PM

Riolku said:
instead of the selectable chunks being [func] [main]([int] [x]) they should be [func ][main(][int ][x)] .
Changing to (toggling ) to the (Expand) Gap Selection Mode we can
make

unexpanded selection mode:
[func] [main]([int] [x]) into

the gap selection mode
[func ][main(][int ][x)]

and pressing/activating some directional toggle
[func][ main][(int][ x][)]

meaning Gap Selection Mode will be a Directional Mode, there are already many directional Actions this seems to be the first
direction selection mode?

Exidex EDITED

3:24 PM

Maybe we should go back to the "magic" approach (possibly with some visualization). I would want to avoid thinking about
directionality of my cursor, especially since it looks like it should be possible to "auto-fix" the text after the change
e.g. to remove foo(bar, spam[, baz]) the syntax mode should understand that after removing baz, , should also be
removed to preserve syntax tree valid
WJH

haxfn

3:26 PM

Exidex

3:29 PM

and we shouldn't try to shoehorn one use case into another

3:29 PM

Or maybe that is not the separation that you had in mind, but at least we should be clear on the purpose of selection modes

3:34 PM

Or, yet again, maybe syntax mode should also be used to edit regular sentences and it should understand the structure of the
sentence. and word mode is just for hot-fixing stuff

3:38 PM

WJH

7:17 PM

I initially had a similar response when the delete sub-mode feature landed of really disliking needing several keypresses to
delete, but it has since grown on me.
Same here, I just dislike having to escape the Delete submode, so the best of both worlds (ergonomics and effectiveness) is
probably making Delete a menu

7:18 PM

Delete submode combines three things: v V (delete with or without gaps), v & / v (Delte forwards/backwards) into the
existing primitive of Core Movements very naturally.
This is also one of the upsides of Delete Submode/Menu that I like

7:19 PM

Exidex said:
Or, yet again, maybe syntax mode should also be used to edit regular sentences and it should understand the structure of
the sentence. and word mode is just for hot-fixing stuff
This is related to one of the idea of parsing "text files" into a syntax tree, with the hierarchy of: Paragraphs -> Sentences ->
Words -> Chars

7:21 PM

Exidex said:
and we shouldn't try to shoehorn one use case into another

7:23 PM

You have highlighted the crux of the problem, we can reliably do that for syntax mode, but being smart for other selection
modes like Word mode is the key challenge and the source of the "ancient dillema" as @WJH called it.
The word mode should be used only for regular sentence modification. For code there is syntax node mode.

I dislike in Expand Selection Action that it gets "stuck".
True, it does get "stuck" for some selection modes

This indeed highlights one of the major difficulties of balancing between consistency and pragmatism
haxfn said:
haxfn said:
[func ][main(][int ][x)] .
this feels exactly like Expand Selection Action .
Riolku let me know if this seems true to you?
I would say that it is, but instead of being a separated action, it is baked into the selection modes

Riolku
haxfn said:

7:28 PM

7:57 PM

[func ][main(][int ][x)] .

this feels exactly like Expand Selection Action . Now that you mention it Riolku :
Making the Expand Selection Action into a selection mode seems a nice generalisation: WJH I dislike in Expand
Selection Action that it gets "stuck".


🌱 Feature > Expand Selection Action

i cant find this action in the docs :/

WJH

7:59 PM

Riolku

8:05 PM

WJH

8:09 PM

Riolku

8:19 PM

as much as i complained about delete one being cumbersome im actually pretty in favour of delete menu, so long as it is
accompanied with change menu

8:22 PM

it has a clear problem and solution, and it is consistent

8:22 PM

re: expand selection action, im conflicted. On the one hand, it has some applications outside change and delete. On the other
hand, I dont see that many of them

8:26 PM

Exidex EDITED

8:27 PM

Yup because that was in this PR (https://github.com/ki-editor/ki-editor/pull/1074 (https://github.com/ki-editor/kieditor/pull/1074))
My thought is this is most useful for change, since delete already has this kind of behaviour with vj and vl... i.e. d]f would be a
nice use case. But that just makes me wonder if change should be a menu and be consistent with delete
change should be a menu and be consistent with delete
Interesting idea
some idle thoughts, delete as a submenu only has three useful followup binds, l, j, v

Another delete vs delete mode idea: delete could be just v but delete mode could be V . Because delete mode is less
frequently used i feel

Riolku

8:29 PM

WJH

8:32 PM

Riolku

8:33 PM

WJH

8:34 PM

Riolku

8:35 PM

We should maybe merge this topic into delete mode lol
Riolku said:
some idle thoughts, delete as a submenu only has three useful followup binds, l, j, v
Actually 5, there are two more which are Previous/Next (u/o), which allows you to delete until then Previous/Next selection

One strong argument for [] is expanding selections on both sides, which delete menu cannot do at present. But vi could
mean 'delete both sides'
Riolku said:
One strong argument for [] is expanding selections on both sides, which delete menu cannot do at present. But vi could
mean 'delete both sides'
We can totally add that into the Delete menu

i think

WJH said:
Riolku said:

some idle thoughts, delete as a submenu only has three useful followup binds, l, j, v
Actually 5, there are two more which are Previous/Next (u/o), which allows you to delete until then Previous/Next
selection
i think this is a strength, we can add more binds like i suggested with vi
WJH

though, that may conflict with vi for line selections

8:35 PM

since i goes to an empty line

8:35 PM

Also now that I think about it probably introduces non-obvious binds/special cases

8:49 PM

WJH

