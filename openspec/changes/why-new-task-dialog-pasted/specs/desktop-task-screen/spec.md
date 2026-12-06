## MODIFIED Requirements

### Requirement: Copy a cancelled task
The side of a cancelled task, archived or not, SHALL offer "Copy into a new task". It SHALL open the New task dialog with "What do you want?" filled with the task's description and the task's images in the dialog; each image the description does not reference SHALL get its reference appended to the description, on a line of its own, in the order the task's images were attached, so that it is attached with the new task. The dialog then works as for any new task: the new task's name is derived from the description's words, not its image references and not the cancelled task's name, and when that name is taken the next free one is used. An image that cannot be read SHALL be left out, with the notice "Not every image could be copied.".

#### Scenario: Copy with images
- **WHEN** the user clicks "Copy into a new task" on a cancelled task `remote-sync` described "Sync todos with a remote server." with one image `01-sketch.png` it does not reference
- **THEN** the New task dialog opens with "Sync todos with a remote server.", a blank line and `![01-sketch](01-sketch.png)`, and `01-sketch.png` shown as a thumbnail

#### Scenario: Copy named from its words
- **WHEN** the user copies the cancelled task `remote-sync` (named by hand) described "Sync todos with a remote server." with the image `01-sketch.png`, and clicks "Add to backlog" without changing anything
- **THEN** a new task `sync-todos-remote-server` is added, with the image attached and its description referencing the attachment's stored name

#### Scenario: Copy of a task named from the same words
- **WHEN** the cancelled task copied is itself named `sync-todos-remote-server`, and the user adds the copy without changing anything
- **THEN** the new task is added as `sync-todos-remote-server-2`

#### Scenario: Image already referenced
- **WHEN** the cancelled task's description already references `01-sketch.png`, one of its images
- **THEN** the dialog opens with the description as it is, and `01-sketch.png` shown as a thumbnail

#### Scenario: Image gone
- **WHEN** one of the task's images cannot be read
- **THEN** the dialog opens with the description and the other images, and "Not every image could be copied." is shown

#### Scenario: Not offered elsewhere
- **WHEN** a closed or a building task is opened
- **THEN** "Copy into a new task" is not offered
