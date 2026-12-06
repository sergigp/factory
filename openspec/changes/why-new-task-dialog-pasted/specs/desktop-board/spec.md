## MODIFIED Requirements

### Requirement: New task dialog
The "New task" dialog SHALL ask "What do you want?" and SHALL NOT ask for a short name: the factory always derives the task's name from the description the dialog adds it with, which leaves out the description's image references (see "Images on a new task"). "Add to backlog" and "Add and start planning" SHALL be disabled while the description is blank or while adding; the latter SHALL add, then plan the task. When the factory refuses the add because the derived name is taken (code `already-exists`, message `task '<slug>' already exists`), the dialog SHALL add the task again under `<slug>-2`, then `<slug>-3`, and so on up to `<slug>-20`, until the factory takes it, `<slug>` being the name the factory's first refusal names, shortened by whole words from its end when needed so the name with its suffix is at most 50 characters; the person SHALL NOT see those refusals. On success the dialog SHALL close; any other refusal, or the twentieth taken name, SHALL be shown in the dialog, which stays open. ⌘↵ on macOS, Ctrl+↵ elsewhere, SHALL do what "Add and start planning" does, and nothing while it is disabled; the footer SHALL say "⌘↵ adds and plans" on macOS and "Ctrl+↵ adds and plans" elsewhere. When the add succeeds but planning is refused, the dialog SHALL switch to an added state: it says "Added to the backlog as <slug>. Planning did not start.", its description can no longer be edited and takes no image, it offers "Close" and "Start planning" in place of "Cancel" and the add buttons, and "Start planning" (also what ⌘↵ or Ctrl+↵ does in the dialog then) SHALL only ask the factory to plan that task, being disabled while it asks, closing the dialog when it goes through and showing a refusal in the dialog otherwise.

#### Scenario: Description required
- **WHEN** the description is blank
- **THEN** both add buttons are disabled, and ⌘↵ or Ctrl+↵ adds nothing

#### Scenario: No short name
- **WHEN** the person opens the New task dialog
- **THEN** it has no "Short name" field, and its footer says "⌘↵ adds and plans" on macOS or "Ctrl+↵ adds and plans" elsewhere

#### Scenario: Name taken
- **WHEN** `add-due-dates` exists and the person adds a task described "Add due dates" (derived name `add-due-dates`)
- **THEN** the dialog closes and the task is in the backlog as `add-due-dates-2`, with no refusal shown

#### Scenario: Next names taken too
- **WHEN** `add-due-dates` and `add-due-dates-2` exist and the person adds a task described "Add due dates"
- **THEN** the task is added as `add-due-dates-3`

#### Scenario: Long name taken
- **WHEN** the derived name is 50 characters long and taken
- **THEN** the task is added under that name with its last word dropped (more if needed) and `-2` appended, at most 50 characters

#### Scenario: Other refusal
- **WHEN** the factory refuses the add with anything but a taken name
- **THEN** the refusal is shown in the dialog, which stays open, and the add is not tried again

#### Scenario: Add and plan from the keyboard
- **WHEN** the person types a description and presses ⌘↵ on macOS (Ctrl+↵ elsewhere)
- **THEN** the task is added and planning starts, as with "Add and start planning"

#### Scenario: Planning refused after add
- **WHEN** the add succeeds and planning is refused
- **THEN** the refusal is shown in the dialog, the dialog says "Added to the backlog as <slug>. Planning did not start." and offers "Start planning" and "Close" but no add button, and the task stays in the backlog

#### Scenario: Planning started again from the dialog
- **WHEN** planning was refused after the add and the user clicks "Start planning" once the factory accepts it
- **THEN** the factory is asked only to plan the task already added, the dialog closes and the task moves to Planning

#### Scenario: Enter after the refusal
- **WHEN** planning was refused after the add and the user presses ⌘↵ (Ctrl+↵ off macOS) in the dialog
- **THEN** the factory is asked only to plan the task already added, never to add it again

#### Scenario: Start planning is busy
- **WHEN** the user clicks "Start planning" in the added state
- **THEN** "Start planning" is disabled until the factory answers, so a double click asks once

#### Scenario: Planning refused again
- **WHEN** planning was refused after the add and "Start planning" is refused again
- **THEN** the dialog stays in its added state showing the new refusal

#### Scenario: Closed after the refusal
- **WHEN** planning was refused after the add and the user clicks "Close"
- **THEN** the dialog closes and the task stays in the backlog

### Requirement: Picking images
Where a form takes images, the person SHALL be able to paste images into its text box, drop image files on it, or choose files with "Add images". Each image taken SHALL be shown under the text box as a thumbnail named by its file name, with "Remove <name>" to drop it before sending. A file that is not a PNG, JPEG, GIF or WebP image, or is over 10 MiB, SHALL NOT be taken, and the form SHALL say why. Pasted text SHALL be left to the text box. In the New task dialog an image taken SHALL also be written into the text (see "Images on a new task"); in every other form the text SHALL be left unchanged.

#### Scenario: Pick two screenshots
- **WHEN** the person chooses `bug.png` and `mockup.jpg` with "Add images"
- **THEN** both are shown as thumbnails, each with its "Remove" button

#### Scenario: Paste a screenshot
- **WHEN** the person pastes an image copied to the clipboard into the text box of a form other than the New task dialog
- **THEN** it is shown as a thumbnail, and the text box's text is unchanged

#### Scenario: Not an image
- **WHEN** the person drops `notes.pdf`
- **THEN** it is not taken and the form says "notes.pdf is not a PNG, JPEG, GIF or WebP image"

#### Scenario: Image too large
- **WHEN** the person picks `huge.png` of 11 MiB
- **THEN** it is not taken and the form says "huge.png is over 10 MiB"

#### Scenario: Remove before sending
- **WHEN** the person clicks "Remove bug.png"
- **THEN** `bug.png` is no longer shown and is not sent

### Requirement: Images on a new task
The New task dialog SHALL take images on its description (see "Picking images") and write each one into the description where the cursor is (at the end when the text box was never focused), as `![<stem>](<name>)` on a line of its own, the cursor left after it; several images taken at once SHALL get one line each, in the order given. `<name>` SHALL be the file's name made safe and unique in the dialog: lowercased, every run of characters other than `a-z` and `0-9` turned into one `-`, no leading or trailing `-`, at most 40 characters, `image` when nothing is left; then `.png`, `.jpg`, `.gif` or `.webp` by its media type; and, when an image already in the dialog has that name, `-2`, `-3`, … before the extension. `<stem>` SHALL be the name without its extension. The thumbnails SHALL show only the images the description references, in the order of their first reference, each named by `<name>`; "Remove <name>" SHALL drop the image and take out of the text every reference to it, and any line it leaves blank. An image whose every reference was deleted from the text SHALL NOT be shown or attached; writing its reference again SHALL bring it back. The dialog's hint SHALL read "Paste (⌘V) or drop a screenshot: it goes in where your cursor is. Removing one here also takes it out of the text." (Ctrl+V off macOS).

Adding SHALL add the task with the description without its references to the dialog's images, and without the lines that leaves blank, so that the task's name comes from its words; when nothing else is left, it SHALL add it with the whole description. It SHALL then attach each referenced image once, in the order of its first reference, then, when at least one image was attached, edit the task's description to the whole description, each reference `(<name>)` naming the attachment the factory stored for it (`(01-screenshot.png)`), the alt text kept, then, for "Add and start planning", plan it. When the add succeeds but an image is refused, the dialog SHALL show the refusal and switch to its added state saying "Added to the backlog as <slug>. Not every image was attached.", without editing the description (which keeps no image reference) or planning, offering "Close" and "Start planning" as after a refused planning. When the images are attached but the edit is refused, the dialog SHALL show the refusal and switch to its added state saying "Added to the backlog as <slug>. Its description does not point at its images.", without planning, offering "Close" and "Start planning" as after a refused planning.

#### Scenario: Paste a screenshot at the cursor
- **WHEN** the description reads "See the board:" followed by a new line, the cursor is at its end, and the person pastes a clipboard image `image.png`
- **THEN** the description reads "See the board:\n![image](image.png)\n" and `image.png` is shown as a thumbnail

#### Scenario: Two images with the same name
- **WHEN** the person pastes a clipboard `image.png` twice
- **THEN** the description references `image.png` and `image-2.png`, and both are shown as thumbnails

#### Scenario: Unsafe file name
- **WHEN** the person drops `My Mockup (v2).JPEG` of type `image/jpeg`
- **THEN** the description gains `![my-mockup-v2](my-mockup-v2.jpg)`

#### Scenario: Add images before typing
- **WHEN** the person opens the dialog, types nothing in the text box and chooses `bug.png` with "Add images"
- **THEN** the description ends with `![bug](bug.png)`

#### Scenario: Remove an image from the strip
- **WHEN** the description references `bug.png` on its own line and the person clicks "Remove bug.png"
- **THEN** the reference and its line are gone from the description and `bug.png` is no longer shown

#### Scenario: Reference deleted from the text
- **WHEN** the person deletes the text `![bug](bug.png)` and adds the task
- **THEN** `bug.png` is no longer shown and is not attached

#### Scenario: Add with images
- **WHEN** the person describes a task, adds `bug.png` and `mockup.png`, moves `![mockup](mockup.png)` above `![bug](bug.png)` and clicks "Add to backlog"
- **THEN** `mockup.png` is attached first as `01-mockup.png`, then `bug.png` as `02-bug.png`, the stored description references `(01-mockup.png)` and `(02-bug.png)`, and the dialog closes

#### Scenario: Add without images
- **WHEN** the person adds a task with no image referenced
- **THEN** the task is added, nothing is attached and its description is not edited

#### Scenario: Name from the words, not the images
- **WHEN** the description reads "See the board:" followed by a pasted `image.png`, and the person clicks "Add to backlog"
- **THEN** the task is added as `see-board`, not a name with `image` or `png` in it, and its stored description is "See the board:" followed by `![image](01-image.png)`

#### Scenario: Description with only images
- **WHEN** the description is only a pasted `image.png` and the person adds it
- **THEN** the task is added with the whole description, so its name is derived from the reference's words, and `image.png` is attached as `01-image.png`

#### Scenario: Image refused after the add
- **WHEN** the add succeeds and the factory refuses an image
- **THEN** the refusal is shown, the dialog says "Added to the backlog as <slug>. Not every image was attached.", the description stays as added, without image references, planning is not started, and "Start planning" only plans the task added

#### Scenario: Edit refused after the images
- **WHEN** the images are attached and the factory refuses the description's edit
- **THEN** the refusal is shown, the dialog says "Added to the backlog as <slug>. Its description does not point at its images.", planning is not started, and "Start planning" only plans the task added

## ADDED Requirements

### Requirement: Markdown preview in the New task dialog
The New task dialog's description SHALL be written in markdown. Above its text box it SHALL show the tabs "Write" and "Preview" and the label "Markdown". "Write" SHALL show the text box. "Preview" SHALL show the description drawn as GitHub-flavoured markdown, as the plan viewer draws a plan, each reference to an image of the dialog drawn as that image, in place, and SHALL say "Nothing to preview" when the description is blank. The thumbnails and "Add images" SHALL stay under both tabs; an image added from "Preview" SHALL be written where the cursor last was.

#### Scenario: Preview
- **WHEN** the description reads "## Why\nSee:\n![board](board.png)" with `board.png` in the dialog, and the person clicks "Preview"
- **THEN** "Why" is shown as a heading, followed by "See:" and the image `board.png` drawn in place, and the toolbar is disabled

#### Scenario: Nothing to preview
- **WHEN** the description is blank and the person clicks "Preview"
- **THEN** the preview says "Nothing to preview"

### Requirement: Markdown toolbar in the New task dialog
Above its text box the New task dialog SHALL show a toolbar with the buttons "Heading", "Bold", "Italic", "List", "Code" and "Link", each acting on the text box's selection and leaving the cursor or selection on the text it acted on. With nothing selected, "Bold", "Italic" and "Code" SHALL insert their markers with the cursor between them, and "Link" SHALL insert `[](url)` with the cursor between the brackets. The toolbar SHALL be disabled under "Preview" and in the dialog's added state.

#### Scenario: Bold a word
- **WHEN** the description reads "Make it fast" with "fast" selected and the person clicks "Bold"
- **THEN** it reads "Make it **fast**" with "fast" still selected

#### Scenario: Italic with nothing selected
- **WHEN** the cursor is at the end of "Make it " and the person clicks "Italic"
- **THEN** the description reads "Make it __" with the cursor between the two `_`

#### Scenario: Heading
- **WHEN** the cursor is in the line "Why" and the person clicks "Heading"
- **THEN** the line reads "## Why"

#### Scenario: List
- **WHEN** the lines "one" and "two" are selected and the person clicks "List"
- **THEN** they read "- one" and "- two"

#### Scenario: Code in a line
- **WHEN** "cargo test" is selected within a line and the person clicks "Code"
- **THEN** it reads "`cargo test`"

#### Scenario: Code over several lines
- **WHEN** two lines are selected and the person clicks "Code"
- **THEN** they are between a line ```` ``` ```` before and one after

#### Scenario: Link
- **WHEN** "the design" is selected and the person clicks "Link"
- **THEN** the text reads "[the design](url)" with `url` selected

#### Scenario: Link with nothing selected
- **WHEN** nothing is selected and the person clicks "Link"
- **THEN** `[](url)` is inserted with the cursor between the brackets
