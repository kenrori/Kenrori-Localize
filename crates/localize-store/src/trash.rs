//! Trash lives entirely in SQLite. No game or export paths enter this API.
use super::*;
use serde::Deserialize;

// Snapshots stay immutable for the entire lifetime of their parent, including
// while in trash. The AFTER trigger runs before SQLite checks the foreign key.
pub const MIGRATION: &str = "
ALTER TABLE projects ADD COLUMN trashed_at INTEGER;
ALTER TABLE projects ADD COLUMN trash_token TEXT CHECK ((trash_token IS NULL) = (trashed_at IS NULL));
CREATE VIEW live_projects AS SELECT * FROM projects WHERE trash_token IS NULL;
CREATE TRIGGER require_trash BEFORE DELETE ON projects WHEN OLD.trash_token IS NULL
    BEGIN SELECT RAISE(ABORT,'project is not in trash'); END;
DROP TRIGGER retained;
CREATE TRIGGER retained BEFORE DELETE ON snapshots
    WHEN EXISTS(SELECT 1 FROM projects WHERE id=OLD.project)
    BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER purge_snapshots AFTER DELETE ON projects
    BEGIN DELETE FROM snapshots WHERE project=OLD.id; END;
PRAGMA user_version=5;";

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrashAction {
    Move,
    Restore,
    Purge,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrashItem {
    pub id: Uuid,
    // A fresh token on each move prevents a stale confirmation from deleting
    // a restored project or another import with the same UUID.
    pub trash_token: Option<Uuid>,
}

impl Store {
    pub fn change_trash(&mut self, action: TrashAction, items: &[TrashItem]) -> Result<()> {
        if items.is_empty() {
            return Err("Hãy chọn dự án.".into());
        }
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let sql = match action {
            TrashAction::Move => {
                "UPDATE projects SET trash_token=?2,trashed_at=unixepoch()
                WHERE id=?1 AND trash_token IS NULL"
            }
            TrashAction::Restore => {
                "UPDATE projects SET trash_token=NULL,trashed_at=NULL
                WHERE id=?1 AND trash_token=?2"
            }
            TrashAction::Purge => "DELETE FROM projects WHERE id=?1 AND trash_token=?2",
        };
        {
            let mut statement = tx.prepare(sql)?;
            for item in items {
                let token = match (action, item.trash_token) {
                    (TrashAction::Move, None) => Uuid::new_v4(),
                    (TrashAction::Restore | TrashAction::Purge, Some(token)) => token,
                    _ => return Err("Trạng thái thùng rác không hợp lệ.".into()),
                };
                if statement.execute(params![item.id.to_string(), token.to_string()])? != 1 {
                    return Err(
                        "Danh sách dự án đã thay đổi. Hãy tải lại thư viện và chọn lại.".into(),
                    );
                }
            }
        }
        tx.commit()?;
        Ok(())
    }
}
