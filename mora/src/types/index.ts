// ---- Sync ----
export type SyncStatus = "synced" | "pending" | "conflict";
export type SyncMode = "auto" | "manual";
export type SyncState =
  | { status: "idle" }
  | { status: "unconfigured" }
  | { status: "syncing"; progress: SyncProgress }
  | { status: "error"; message: string };

export interface SyncProgress {
  total_files: number;
  completed_files: number;
  total_bytes: number;
  transferred_bytes: number;
  current_file: string | null;
}

// ---- Folder ----
export interface FolderNode {
  id: string;
  name: string;
  path: string;
  parent_id: string | null;
  children: FolderNode[];
  sync_status: SyncStatus;
  created_at: number;
  updated_at: number;
  project_id: string | null;
}

// ---- Project ----
export interface ProjectItem {
  id: string;
  name: string;
  root_path: string;
  created_at: number;
  updated_at: number;
}

// ---- File ----
export type MediaType = "image" | "video" | "audio";
export type ViewMode = "xl" | "lg" | "md" | "sm";
export type ThumbnailSize = "xs" | "sm" | "md" | "lg";

export interface FileItem {
  id: string;
  folder_id: string;
  name: string;
  extension: string;
  media_type: MediaType;
  size: number;
  local_path: string;
  remote_path: string | null;
  content_hash: string | null;
  thumbnail_path: string | null;
  sync_status: SyncStatus;
  created_at: number;
  updated_at: number;
}

export interface FileDetail extends FileItem {
  // Extended info for detail view
}

// ---- Favorites & Recent ----
export interface FavoriteItem {
  id: string;
  folder_id: string;
  folder_name: string;
  folder_path: string;
  sort_order: number;
}

export interface RecentFolderItem {
  id: string;
  folder_id: string;
  folder_name: string;
  folder_path: string;
  accessed_at: number;
}

// ---- Storage ----
export type StorageProvider =
  | "aws_s3"
  | "tencent_cos"
  | "aliyun_oss"
  | "custom_s3";

export interface StorageConfig {
  id: string;
  provider: StorageProvider;
  endpoint: string;
  access_key: string;
  secret_key: string;
  bucket: string;
  region: string;
  is_active: boolean;
  created_at: number;
  updated_at: number;
}

export interface StorageConfigInput {
  provider: StorageProvider;
  endpoint: string;
  access_key: string;
  secret_key: string;
  bucket: string;
  region: string;
}

export interface ConnectionTestResult {
  success: boolean;
  message: string;
}

// ---- Conflict ----
export type ConflictResolution = "keep_local" | "keep_remote" | "keep_both";

export interface ConflictItem {
  file_id: string;
  file_name: string;
  local_hash: string;
  remote_hash: string;
  local_modified: number;
  remote_modified: number;
}
