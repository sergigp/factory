## ADDED Requirements

### Requirement: Auto build in the New task dialog
The New task dialog SHALL have a checkbox "Auto build", unchecked whenever the dialog opens (a copied task's dialog included), with the hint "Once the plan is ready, building starts without your approval." Both "Add to backlog" and "Add and start planning" (and ⌘↵ or Ctrl+↵) SHALL add the task with `auto_build` set to whether it is checked. It SHALL be disabled while adding and in the dialog's added state.

#### Scenario: Unchecked by default
- **WHEN** the person opens the New task dialog
- **THEN** it shows the "Auto build" checkbox unchecked, with its hint

#### Scenario: Add and plan with auto build
- **WHEN** the person describes a task, checks "Auto build" and clicks "Add and start planning"
- **THEN** the factory is asked to add the task with `auto_build` true, then to plan it, and the dialog closes

#### Scenario: Add to backlog with auto build
- **WHEN** the person describes a task, checks "Auto build" and clicks "Add to backlog"
- **THEN** the factory is asked to add the task with `auto_build` true, and not to plan it

#### Scenario: Add without auto build
- **WHEN** the person describes a task and clicks "Add and start planning" without checking "Auto build"
- **THEN** the factory is asked to add the task with `auto_build` false

#### Scenario: Locked after a refused planning
- **WHEN** the add succeeded with "Auto build" checked and planning was refused
- **THEN** the dialog's added state shows "Auto build" checked and disabled
