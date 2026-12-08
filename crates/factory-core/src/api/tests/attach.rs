use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::attachment::attachment::Attachment;
use crate::domain::attachment::attachment_name::AttachmentName;
use crate::domain::attachment::image_bytes::ImageBytes;
use crate::domain::attachment::media_type::MediaType;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::file_attachment_repository::{
    AttachmentRepository, FileAttachmentRepository,
};
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    attachment_repository, config_repository, slug, some_config, some_task, task_in,
    task_repository,
};
use crate::views::attachment_view::{AttachmentContentView, AttachmentView};

use super::support::*;

#[test]
fn it_should_attach_an_image_to_a_task_in_the_backlog() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let attachments = attachment_repository(&dir);

    let response = api(&dir).execute(&here(&dir), attach("screenshot.png", "image/png"));

    assert_eq!(
        response,
        Ok(Reply::Attachment(AttachmentView {
            name: "01-screenshot.png".to_string(),
            media_type: "image/png".to_string(),
            bytes: 4,
            path: attached_at(&dir, "01-screenshot.png"),
        }))
    );
    assert_eq!(
        attachments.list(&slug()).unwrap(),
        vec![attachment(1, "screenshot.png", MediaType::Png)]
    );
    assert_eq!(
        attachments
            .content(
                &slug(),
                &attachment(1, "screenshot.png", MediaType::Png).name
            )
            .unwrap(),
        image()
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_number_attachments_in_the_order_attached() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    let attachments = attachment_repository(&dir);
    attached(&attachments, "screenshot.png", MediaType::Png);

    let response = api(&dir).execute(&here(&dir), attach("My Mockup (v2).JPEG", "image/jpeg"));

    assert_eq!(
        response,
        Ok(Reply::Attachment(AttachmentView {
            name: "02-my-mockup-v2.jpg".to_string(),
            media_type: "image/jpeg".to_string(),
            bytes: 4,
            path: attached_at(&dir, "02-my-mockup-v2.jpg"),
        }))
    );
    assert_eq!(
        attachments.list(&slug()).unwrap(),
        vec![
            attachment(1, "screenshot.png", MediaType::Png),
            attachment(2, "my-mockup-v2", MediaType::Jpeg)
        ]
    );
}

#[test]
fn it_should_attach_to_a_blocked_task_and_to_a_plan_waiting_for_review() {
    let blocked = Task {
        blocked: Some("which format?".to_string()),
        ..task_in(Phase::Building)
    };
    let names: Vec<Result<Reply, ApiError>> = [blocked, task_in(Phase::ReadyToBuild)]
        .into_iter()
        .map(|task| {
            let dir = TestFactoryDir::new();
            config_repository(&dir, &some_config());
            task_repository(&dir, &[task]);
            api(&dir).execute(&here(&dir), attach("screenshot.png", "image/png"))
        })
        .map(|reply| {
            reply.map(|reply| match reply {
                Reply::Attachment(view) => Reply::Attachment(AttachmentView {
                    path: String::new(),
                    ..view
                }),
                other => other,
            })
        })
        .collect();

    let attached = Ok(Reply::Attachment(AttachmentView {
        name: "01-screenshot.png".to_string(),
        media_type: "image/png".to_string(),
        bytes: 4,
        path: String::new(),
    }));
    assert_eq!(names, vec![attached.clone(), attached]);
}

#[test]
fn it_should_fail_to_attach_if_the_task_does_not_wait_on_a_human() {
    let refusals: Vec<(Result<Reply, ApiError>, Vec<Attachment>)> =
        [Phase::Planning, Phase::Closed]
            .into_iter()
            .map(|phase| {
                let dir = TestFactoryDir::new();
                config_repository(&dir, &some_config());
                task_repository(&dir, &[task_in(phase)]);
                let response =
                    api(&dir).execute(&here(&dir), attach("screenshot.png", "image/png"));
                (response, attachment_repository(&dir).list(&slug()).unwrap())
            })
            .collect();

    assert_eq!(
        refusals,
        vec![
            (
                Err(ApiError::new(
                    ErrorCode::IllegalMove,
                    "cannot attach images to a task in planning"
                )),
                vec![]
            ),
            (
                Err(ApiError::new(
                    ErrorCode::IllegalMove,
                    "cannot attach images to a task in closed"
                )),
                vec![]
            ),
        ]
    );
}

#[test]
fn it_should_fail_to_attach_if_the_task_is_missing() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[]);

    let response = api(&dir).execute(&here(&dir), attach("screenshot.png", "image/png"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NotFound,
            "task 'add-due-dates' not found"
        ))
    );
    assert_eq!(attachment_repository(&dir).list(&slug()).unwrap(), vec![]);
}

#[test]
fn it_should_detach_an_image_of_a_backlog_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let attachments = attachment_repository(&dir);
    attached(&attachments, "a.png", MediaType::Png);
    attached(&attachments, "b.jpg", MediaType::Jpeg);

    let response = api(&dir).execute(&here(&dir), detach("01-a.png"));

    assert_eq!(
        response,
        Ok(Reply::Attachment(AttachmentView {
            name: "01-a.png".to_string(),
            media_type: "image/png".to_string(),
            bytes: 4,
            path: attached_at(&dir, "01-a.png"),
        }))
    );
    assert_eq!(
        attachments.list(&slug()).unwrap(),
        vec![attachment(2, "b", MediaType::Jpeg)]
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_number_the_next_image_after_a_detach() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    let attachments = attachment_repository(&dir);
    attached(&attachments, "a.png", MediaType::Png);
    attached(&attachments, "b.jpg", MediaType::Jpeg);
    api(&dir).execute(&here(&dir), detach("01-a.png")).unwrap();

    let response = api(&dir).execute(&here(&dir), attach("c.png", "image/png"));

    assert_eq!(
        response,
        Ok(Reply::Attachment(AttachmentView {
            name: "03-c.png".to_string(),
            media_type: "image/png".to_string(),
            bytes: 4,
            path: attached_at(&dir, "03-c.png"),
        }))
    );
}

#[test]
fn it_should_fail_to_detach_if_the_task_is_past_the_backlog() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Planning)]);
    let attachments = attachment_repository(&dir);
    attached(&attachments, "a.png", MediaType::Png);

    let response = api(&dir).execute(&here(&dir), detach("01-a.png"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::IllegalMove,
            "cannot remove images from a task in planning"
        ))
    );
    assert_eq!(
        attachments.list(&slug()).unwrap(),
        vec![attachment(1, "a", MediaType::Png)]
    );
}

#[test]
fn it_should_fail_to_detach_an_image_the_task_does_not_list() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let attachments = attachment_repository(&dir);
    attached(&attachments, "a.png", MediaType::Png);

    let response = api(&dir).execute(&here(&dir), detach("../task.json"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::AttachmentNotFound,
            "attachment '../task.json' not found for task 'add-due-dates'"
        ))
    );
    assert_eq!(
        attachments.list(&slug()).unwrap(),
        vec![attachment(1, "a.png", MediaType::Png)]
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_fail_to_detach_if_the_task_is_missing() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[]);

    let response = api(&dir).execute(&here(&dir), detach("01-a.png"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NotFound,
            "task 'add-due-dates' not found"
        ))
    );
}

#[test]
fn it_should_fail_to_attach_if_it_is_not_an_image() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);

    let response = api(&dir).execute(&here(&dir), attach("notes.pdf", "application/pdf"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "an image must be PNG, JPEG, GIF or WebP, not 'application/pdf'"
        ))
    );
    assert_eq!(attachment_repository(&dir).list(&slug()).unwrap(), vec![]);
}

#[test]
fn it_should_list_the_attachments_in_the_task_status() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    let attachments = attachment_repository(&dir);
    attached(&attachments, "screenshot.png", MediaType::Png);
    attached(&attachments, "mockup.jpg", MediaType::Jpeg);
    let empty = TestFactoryDir::new();
    config_repository(&empty, &some_config());
    task_repository(&empty, &[some_task()]);

    let status = api(&dir).query(&here(&dir), Query::Status { task: task() });
    let without_folder = api(&empty).query(&here(&empty), Query::Status { task: task() });
    let list = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        attachments_of(status),
        vec![Some(vec![
            AttachmentView {
                name: "01-screenshot.png".to_string(),
                media_type: "image/png".to_string(),
                bytes: 4,
                path: attached_at(&dir, "01-screenshot.png"),
            },
            AttachmentView {
                name: "02-mockup.jpg".to_string(),
                media_type: "image/jpeg".to_string(),
                bytes: 4,
                path: attached_at(&dir, "02-mockup.jpg"),
            },
        ])]
    );
    assert_eq!(attachments_of(without_folder), vec![Some(vec![])]);
    assert_eq!(attachments_of(list), vec![None]);
}

#[test]
fn it_should_read_an_attachment_by_its_name() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    attached(
        &attachment_repository(&dir),
        "screenshot.png",
        MediaType::Png,
    );

    let response = api(&dir).query(
        &here(&dir),
        Query::Attachment {
            task: task(),
            name: "01-screenshot.png".to_string(),
        },
    );

    assert_eq!(
        response,
        Ok(Reply::AttachmentContent(AttachmentContentView {
            name: "01-screenshot.png".to_string(),
            media_type: "image/png".to_string(),
            content: image(),
        }))
    );
}

#[test]
fn it_should_fail_to_read_an_attachment_the_task_does_not_list() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    attached(
        &attachment_repository(&dir),
        "screenshot.png",
        MediaType::Png,
    );

    let refusals: Vec<Result<Reply, ApiError>> = ["../task.json", "09-nothing.png"]
        .into_iter()
        .map(|name| {
            api(&dir).query(
                &here(&dir),
                Query::Attachment {
                    task: task(),
                    name: name.to_string(),
                },
            )
        })
        .collect();

    assert_eq!(
        refusals,
        vec![
            Err(ApiError::new(
                ErrorCode::AttachmentNotFound,
                "attachment '../task.json' not found for task 'add-due-dates'"
            )),
            Err(ApiError::new(
                ErrorCode::AttachmentNotFound,
                "attachment '09-nothing.png' not found for task 'add-due-dates'"
            )),
        ]
    );
}

fn attach(name: &str, media_type: &str) -> Command {
    Command::Attach {
        task: task(),
        name: name.to_string(),
        media_type: media_type.to_string(),
        content: image(),
    }
}

fn detach(name: &str) -> Command {
    Command::Detach {
        task: task(),
        name: name.to_string(),
    }
}

/// A PNG's signature: an image, as far as the factory looks.
fn image() -> Vec<u8> {
    vec![0x89, b'P', b'N', b'G']
}

fn attachment(number: u32, given: &str, media_type: MediaType) -> Attachment {
    Attachment {
        name: AttachmentName::numbered(number, given, media_type),
        bytes: 4,
    }
}

/// Stores `given` as the task's next attachment, as if attached before.
fn attached(attachments: &FileAttachmentRepository, given: &str, media_type: MediaType) {
    let number = attachments.list(&slug()).unwrap().len() as u32 + 1;
    attachments
        .insert(
            &slug(),
            &attachment(number, given, media_type),
            &ImageBytes::new(image()).unwrap(),
        )
        .unwrap();
}

/// The attachments of each task a reply shows.
fn attachments_of(reply: Result<Reply, ApiError>) -> Vec<Option<Vec<AttachmentView>>> {
    match reply.unwrap() {
        Reply::Task(view) => vec![view.attachments],
        Reply::Tasks(list) => list
            .tasks
            .into_iter()
            .map(|view| view.attachments)
            .collect(),
        other => panic!("not a task: {other:?}"),
    }
}

/// Where the task's attachment `name` is stored, as views show it.
fn attached_at(dir: &TestFactoryDir, name: &str) -> String {
    dir.paths()
        .attachments_dir(&slug())
        .join(name)
        .display()
        .to_string()
}
