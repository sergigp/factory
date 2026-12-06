## ADDED Requirements

### Requirement: Live tail on running cards
A card of a task whose agent is running and whose `current_log` is known SHALL follow that log from its last 50 lines and show, under its status, the last 5 tool calls or messages of the agent, one line each (a tool call as its tool's name and what it works on, a message as its first line), cut to the card's width, the last one followed by a blinking cursor. The card SHALL stop following when it leaves the board, when the agent stops running, or when `current_log` changes, and then follow the new log. A card whose log cannot be followed SHALL show no tail and no error.

#### Scenario: Agent at work
- **WHEN** the agent planning `add-due-dates` has written calls to Read `src/todo.rs` and Bash `cargo test`
- **THEN** its card in Planning shows "Read src/todo.rs" then "Bash cargo test" with the cursor after the last

#### Scenario: Agent done
- **WHEN** the agent stops running on the task
- **THEN** its card shows no live tail
