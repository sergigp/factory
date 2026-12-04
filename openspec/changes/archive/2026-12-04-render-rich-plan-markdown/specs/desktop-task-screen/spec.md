# Spec Delta

## MODIFIED Requirements

### Requirement: Plan viewer
The plan viewer SHALL show one tab per plan file, labelled by its path with the plan folder prefix removed, the first file selected; the selected file's full path; and its content rendered as GitHub-flavoured markdown, with mermaid diagrams drawn (see "Diagrams in a plan"). "Open in VS Code" SHALL open the shown file on the server's machine (path under the task's worktree unless the factory gave an absolute path; see `desktop-shell`), saying a failure as a passing notice. With no plan files it SHALL say "This task has no plan files yet.".

#### Scenario: Switch file
- **WHEN** the user clicks the tab of another plan file
- **THEN** that file is rendered as markdown

## ADDED Requirements

### Requirement: GitHub-flavoured markdown in a plan
The plan viewer SHALL render GitHub-flavoured markdown: tables as tables (a table wider than the column scrolls on its own), task list items with a checkbox that cannot be changed, strikethrough, and bare URLs as links.

#### Scenario: Table
- **WHEN** a plan file has a GFM table with a header row and two rows
- **THEN** the plan viewer shows a table with those column headers and two rows of cells

#### Scenario: Task list
- **WHEN** a plan file has `- [x] done` and `- [ ] to do`
- **THEN** each item shows a disabled checkbox, the first checked and the second not

### Requirement: Diagrams in a plan
A fenced code block whose language is `mermaid` SHALL be shown as the diagram it describes, labelled by its title when the block gives one ("Diagram" otherwise) and scaled down to fit the column. Until it is drawn, its source SHALL be shown as a code block. Code blocks in any other language SHALL stay code blocks.

#### Scenario: Diagram drawn
- **WHEN** a plan file has a ```` ```mermaid ```` block with a flowchart titled "Modules touched"
- **THEN** the plan viewer shows a figure "Modules touched" with the drawn diagram in place of the code block

#### Scenario: Other code stays code
- **WHEN** a plan file has a ```` ```rust ```` block
- **THEN** it is shown as a code block

### Requirement: Diagram that cannot be drawn
A mermaid block that cannot be drawn SHALL be shown as its source in a code block, under the line "This diagram could not be drawn: <reason>", the reason being the diagram library's message. The other diagrams and the rest of the file SHALL still be shown.

#### Scenario: Invalid diagram
- **WHEN** a plan file has a mermaid block with a syntax error and, after it, a valid one
- **THEN** the first shows "This diagram could not be drawn:" with the reason and its source, and the second is drawn

### Requirement: Diagram source
Each drawn diagram SHALL offer "Show source", which shows the block's text in place of the diagram, and then "Show diagram", which shows the diagram again.

#### Scenario: Toggle source
- **WHEN** the user clicks "Show source" on a drawn diagram
- **THEN** its source is shown in place of the diagram and the button reads "Show diagram"

### Requirement: Diagram at full size
Each drawn diagram SHALL offer "Full size", which opens a dialog titled by the diagram's label showing it at its natural size, scrolling when larger than the dialog, with "Zoom out" and "Zoom in" (from 25% to 400%, starting at 100%) and the zoom shown as a percentage. Escape or a click outside SHALL close it.

#### Scenario: Open full size
- **WHEN** the user clicks "Full size" on the diagram "Modules touched"
- **THEN** a dialog "Modules touched" shows the diagram at 100%

#### Scenario: Zoom in
- **WHEN** the user clicks "Zoom in" in the full-size dialog
- **THEN** the zoom reads 125% and the diagram is drawn larger

### Requirement: Diagrams are untrusted
A diagram SHALL be drawn as inert content: no script, event handler or markup from its text SHALL run or reach the page as an element, and its click directives (`click`, `call`, `href`) SHALL do nothing. Markup in a label SHALL be shown as text, with what makes it unsafe (such as event handler attributes) removed.

#### Scenario: Script in a label
- **WHEN** a diagram's node label is `<img src=x onerror=alert(1)>`
- **THEN** the diagram is drawn, no script runs, the page gains no `img` element from it and the label reads `<img src="x">`

#### Scenario: Click directive
- **WHEN** a flowchart has `click A "https://example.com"` and the user clicks node A
- **THEN** nothing opens and the page does not navigate

### Requirement: Diagram library loaded on demand
The code that draws diagrams SHALL be loaded only when a shown plan file has a mermaid block, once per page, so the board and a task without diagrams load nothing more than before.

#### Scenario: Board without diagrams
- **WHEN** the board and a plan file without mermaid blocks are opened
- **THEN** the page does not download the diagram library
