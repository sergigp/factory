## ADDED Requirements

### Requirement: Images with an answer or with feedback
The comment of "Your answer", the comment of the questions panel and the feedback box of "Your verdict" SHALL take images (see `desktop-board` "Picking images"). Sending SHALL attach each image in order first, then send the answer or the feedback; when an image is refused, the refusal SHALL be shown, nothing else is sent, and the form keeps what was written and the images. The findings panel takes no images.

#### Scenario: Feedback with a mockup
- **WHEN** the person writes feedback, adds `mockup.png` and clicks "Send feedback, plan again"
- **THEN** `mockup.png` is attached, the feedback is sent and the board is shown with "Feedback sent. The task is back in Planning."

#### Scenario: Answers with a screenshot
- **WHEN** the person answers the questions, adds `bug.png` to the comment and sends
- **THEN** `bug.png` is attached before the answers and the notice is "Answers sent. An agent resumed <phase>."

#### Scenario: Image refused
- **WHEN** the factory refuses an image of an answer
- **THEN** the refusal is shown, the task is not answered, and the comment and the images stay in the form

### Requirement: Images beside the task
The side SHALL show, under the task's description, the task's images as a list named "Images", each a thumbnail button "Open <name>", in the order attached, and nothing when the task has none. Opening one SHALL show the image at full size in a dialog titled with its name.

#### Scenario: Task with a screenshot
- **WHEN** a task with `01-bug.png` and `02-mockup.jpg` is opened
- **THEN** the side shows "Open 01-bug.png" and "Open 02-mockup.jpg" with their images

#### Scenario: Open an image
- **WHEN** the person clicks "Open 01-bug.png"
- **THEN** a dialog titled "01-bug.png" shows the image at full size
