export type SortMode = "copy_to_output" | "in_place";

export type DateSource =
  | "exif"
  | "filename"
  | "modified_time"
  | "created_time"
  | "unknown";

export type FileCategory =
  | "screenshot"
  | "snapchat"
  | "camera_photo"
  | "video"
  | "raw"
  | "other";

export interface DateRegexRule {
  name: string;
  pattern: string;
  chrono_format: string;
  has_time: boolean;
}

export interface ResolutionSize {
  width: number;
  height: number;
}

export interface RuleConfig {
  naming_template: string;
  date_regexes: DateRegexRule[];
  screenshot_patterns: string[];
  screenshot_resolutions: ResolutionSize[];
  snapchat_patterns: string[];
  snapchat_resolutions: ResolutionSize[];
  raw_extensions: string[];
  video_extensions: string[];
  image_extensions: string[];
}

export interface PlannedFileChange {
  group_id: number;
  old_path: string;
  new_path: string;
  old_name: string;
  new_name: string;
  date_source: DateSource;
  date_source_label: string;
  low_confidence: boolean;
  category: FileCategory;
  collision: boolean;
  collision_suffix: string | null;
  blake3_hash: string;
  is_companion: boolean;
}

export interface DuplicateGroup {
  blake3_hash: string;
  paths: string[];
  size_bytes: number;
}

export interface PreviewPlan {
  items: PlannedFileChange[];
  duplicates: DuplicateGroup[];
  total_groups: number;
  collision_count: number;
  low_confidence_count: number;
}

export interface ApplyResult {
  processed_files: number;
  undo_log_path: string | null;
  mode: SortMode;
}

export interface ScanProgress {
  processed: number;
  total: number;
}