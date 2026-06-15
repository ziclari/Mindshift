PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS baskets (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  description TEXT,
  color TEXT,
  icon TEXT,
  parent_id TEXT,
  position INTEGER NOT NULL DEFAULT 0,
  x REAL NOT NULL DEFAULT 32,
  y REAL NOT NULL DEFAULT 32,
  width REAL NOT NULL DEFAULT 280,
  height REAL NOT NULL DEFAULT 120,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,

  CHECK (
      parent_id IS NULL
      OR parent_id != id
  ),

  FOREIGN KEY (parent_id)
    REFERENCES baskets(id)
    ON DELETE SET NULL
);

CREATE INDEX IF NOT EXISTS idx_baskets_parent_id
ON baskets(parent_id);

CREATE TABLE IF NOT EXISTS notes (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  content TEXT NOT NULL,
  basket_id TEXT,
  x REAL NOT NULL DEFAULT 0,
  y REAL NOT NULL DEFAULT 0,
  width REAL NOT NULL DEFAULT 280,
  height REAL NOT NULL DEFAULT 180,
  position INTEGER NOT NULL DEFAULT 0,
  is_archived INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,

  FOREIGN KEY (basket_id) REFERENCES baskets(id)
    ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS note_links (
  id TEXT PRIMARY KEY,
  source_note_id TEXT NOT NULL,
  target_note_id TEXT NOT NULL,
  link_type TEXT NOT NULL DEFAULT 'related',
  created_at TEXT NOT NULL,

  FOREIGN KEY (source_note_id) REFERENCES notes(id)
    ON DELETE CASCADE,

  FOREIGN KEY (target_note_id) REFERENCES notes(id)
    ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS tags (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL UNIQUE,
  color TEXT,
  created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS note_tags (
  note_id TEXT NOT NULL,
  tag_id TEXT NOT NULL,

  PRIMARY KEY (note_id, tag_id),

  FOREIGN KEY (note_id) REFERENCES notes(id)
    ON DELETE CASCADE,

  FOREIGN KEY (tag_id) REFERENCES tags(id)
    ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS schedules (
  id TEXT PRIMARY KEY,
  note_id TEXT,
  title TEXT NOT NULL,
  due_at TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'pending',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,

  FOREIGN KEY (note_id) REFERENCES notes(id)
    ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS pomodoro_sessions (
  id TEXT PRIMARY KEY,
  note_id TEXT,
  started_at TEXT NOT NULL,
  ended_at TEXT,
  duration_minutes INTEGER NOT NULL DEFAULT 25,
  status TEXT NOT NULL DEFAULT 'running',

  FOREIGN KEY (note_id) REFERENCES notes(id)
    ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS ai_actions (
  id TEXT PRIMARY KEY,
  action_type TEXT NOT NULL,
  payload TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'pending',
  created_at TEXT NOT NULL,
  confirmed_at TEXT
);

CREATE TABLE IF NOT EXISTS settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
