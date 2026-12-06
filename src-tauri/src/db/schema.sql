-- DyNamik local database schema (section 7).
-- Designed to support a later central/remote database: every table uses
-- a UUID-capable TEXT primary key rather than an autoincrement integer,
-- so rows generated locally never collide with rows synced from a server.

PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS vehicles (
    id                      TEXT PRIMARY KEY,
    manufacturer            TEXT NOT NULL,
    model                   TEXT,
    production_year         INTEGER,
    vin                     TEXT,
    infotainment_system     TEXT,
    hardware_version        TEXT,
    firmware_version        TEXT,
    created_at              TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at              TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS modifications (
    id                      TEXT PRIMARY KEY,
    name                    TEXT NOT NULL,
    manufacturer            TEXT NOT NULL,
    supported_vehicles      TEXT, -- JSON array, kept loosely typed pending Phase 2+ data modeling
    supported_head_units    TEXT, -- JSON array
    supported_firmware      TEXT, -- JSON array
    required_tools          TEXT, -- JSON array, e.g. ["E-Sys", "idrive7-8-ssh-root", "mgu-store"]
    required_connection     TEXT, -- e.g. "ENET"
    installation_procedure  TEXT,
    license_info            TEXT,
    risk_info               TEXT,
    compatibility_status    TEXT NOT NULL DEFAULT 'not_verified'
        CHECK (compatibility_status IN ('compatible', 'not_verified', 'known_incompatible')),
    created_at              TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at              TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS installations (
    id                      TEXT PRIMARY KEY,
    vehicle_id              TEXT NOT NULL REFERENCES vehicles(id),
    modification_id         TEXT NOT NULL REFERENCES modifications(id),
    installation_type       TEXT NOT NULL,
    install_date            TEXT NOT NULL DEFAULT (datetime('now')),
    software_version        TEXT,
    backup_reference        TEXT, -- path/identifier of the backup manifest used
    outcome                 TEXT NOT NULL DEFAULT 'in_progress'
        CHECK (outcome IN ('in_progress', 'success', 'failed', 'aborted')),
    failure_stage           TEXT, -- one of installation::Stage, if outcome = 'failed'
    error_log               TEXT,
    created_at              TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_installations_vehicle ON installations(vehicle_id);
CREATE INDEX IF NOT EXISTS idx_vehicles_vin ON vehicles(vin);

-- Seed data: BMW's "Unlock MGU Store" as a known modification record, so
-- the schema isn't empty of the one real modification this phase targets.
-- Other manufacturers' modifications are intentionally NOT seeded here —
-- section 8 keeps them UI-only placeholders, not database rows implying
-- they're selectable.
INSERT OR IGNORE INTO modifications (
    id, name, manufacturer, supported_head_units, required_tools,
    required_connection, compatibility_status, risk_info
) VALUES (
    'bmw-unlock-mgu-store',
    'Unlock MGU Store',
    'BMW',
    '["iDrive 7 MGU", "iDrive 8 MGU (BDC3)", "iDrive 8 MGU (BCP)"]',
    '["E-Sys (user-provided, proprietary)", "idrive7-8-ssh-root", "mgu-store"]',
    'ENET',
    'not_verified',
    'Flashing can erase coding information, CAFD definitions, and may affect Digital Key pairings. A verified backup is required before flashing.'
);
