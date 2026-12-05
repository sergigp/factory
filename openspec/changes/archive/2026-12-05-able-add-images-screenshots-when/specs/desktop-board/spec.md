## ADDED Requirements

### Requirement: Picking images
Where a form takes images, the person SHALL be able to paste images into its text box, drop image files on it, or choose files with "Add images". Each image taken SHALL be shown under the text box as a thumbnail named by its file name, with "Remove <name>" to drop it before sending. A file that is not a PNG, JPEG, GIF or WebP image, or is over 10 MiB, SHALL NOT be taken, and the form SHALL say why. Pasted text SHALL be left to the text box.

#### Scenario: Pick two screenshots
- **WHEN** the person chooses `bug.png` and `mockup.jpg` with "Add images"
- **THEN** both are shown as thumbnails, each with its "Remove" button

#### Scenario: Paste a screenshot
- **WHEN** the person pastes an image copied to the clipboard into the text box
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
The New task dialog SHALL take images on its description (see "Picking images"). Adding SHALL add the task, then attach each image in order, then, for "Add and start planning", plan it. When the add succeeds but an image is refused, the dialog SHALL show the refusal and switch to its added state saying "Added to the backlog as <slug>. Not every image was attached.", offering "Close" and "Start planning" as after a refused planning.

#### Scenario: Add with images
- **WHEN** the person describes a task, adds `bug.png` and clicks "Add to backlog"
- **THEN** the task is added with `bug.png` attached and the dialog closes

#### Scenario: Image refused after the add
- **WHEN** the add succeeds and the factory refuses an image
- **THEN** the refusal is shown, the dialog says "Added to the backlog as <slug>. Not every image was attached.", planning is not started, and "Start planning" only plans the task added
