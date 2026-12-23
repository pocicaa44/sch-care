export type Role = 'student' | 'admin' | 'superadmin';
export type ReportStatus = 'menunggu' | 'ditinjau' | 'diproses' | 'selesai' | 'ditolak';
export type Priority = 'rendah' | 'sedang' | 'tinggi' | 'darurat';
export type Visibility = 'public' | 'private';
export type SlaState = 'on_track' | 'near_due' | 'overdue' | 'met' | 'breached' | 'stopped';
export type Appearance = 'light' | 'dark' | 'system';

export interface UserSummary {
	id: string;
	username: string;
	name: string;
	role: Role;
	is_active: boolean;
	must_change_password: boolean;
}

export interface AuthResponse {
	user: UserSummary;
	csrf_token: string;
}

export interface BrandingResponse {
	app_name: string;
	school_name: string;
	upload_max_photos: number;
	upload_max_file_mb: number;
	edit_window_hours: number;
	resolution_confirm_hours: number;
}

export interface CategoryItem {
	id: string;
	name: string;
	description: string | null;
	is_sensitive: boolean;
	is_active: boolean;
}

export interface LocationItem {
	id: string;
	name: string;
	description: string | null;
	is_active: boolean;
}

export interface CatalogResponse {
	categories: CategoryItem[];
	locations: LocationItem[];
}

export interface SlaSummary {
	state: SlaState;
	is_overdue: boolean;
	is_near_due: boolean;
	remaining_seconds: number;
}

export interface PublicReportItem {
	id: string;
	title: string;
	description_preview: string;
	category_id: string;
	category_name: string;
	location_id: string;
	location_name: string;
	status: ReportStatus;
	priority: Priority;
	visibility: Visibility;
	sla_due_at: string;
	sla: SlaSummary;
	thumb_attachment_id: string | null;
	created_at: string;
	updated_at: string;
}

export interface PaginatedResponse<T> {
	items: T[];
	total: number;
	page: number;
	per_page: number;
	total_pages: number;
}

export interface AdminReportListItem {
	id: string;
	title: string;
	description_preview: string;
	category_id: string;
	category_name: string;
	category_is_sensitive: boolean;
	location_id: string;
	location_name: string;
	reporter_id: string;
	reporter_name: string;
	reporter_username: string;
	reporter_is_active: boolean;
	visibility: Visibility;
	status: ReportStatus;
	priority: Priority;
	sla_due_at: string;
	sla: SlaSummary;
	is_read_by_admin: boolean;
	is_duplicate: boolean;
	primary_report_id: string | null;
	is_deleted_by_student: boolean;
	thumb_attachment_id: string | null;
	created_at: string;
	updated_at: string;
}

export interface AttachmentDto {
	id: string;
	kind: 'report' | 'resolution' | 'response';
	mime_type: string;
	width: number;
	height: number;
	stored_size: number;
	created_at: string;
}

export interface MessageDto {
	id: string;
	sender_role: Role;
	sender_label: string;
	body: string;
	is_info_request: boolean;
	created_at: string;
	attachments: AttachmentDto[];
}

export interface StatusHistoryDto {
	id: string;
	previous_status: string | null;
	new_status: ReportStatus;
	actor_role: string;
	public_note: string | null;
	reason: string | null;
	created_at: string;
}

export interface ResolutionDto {
	id: string;
	note: string | null;
	no_photo_reason: string | null;
	confirmation_status: 'pending' | 'confirmed_manual' | 'confirmed_auto' | 'objected';
	confirmation_deadline: string;
	confirmed_at: string | null;
	created_at: string;
	attachments: AttachmentDto[];
}

export interface ObjectionDto {
	id: string;
	objection_type: 'resolution' | 'rejection';
	reason: string;
	status: 'open' | 'reviewed';
	resolution_note: string | null;
	created_at: string;
}

export interface ChangeHistoryDto {
	id: string;
	field_name: string;
	before_value: unknown;
	after_value: unknown;
	actor_role: string;
	change_type: string;
	created_at: string;
}

export interface ReportPermissions {
	can_edit: boolean;
	can_delete: boolean;
	can_reply: boolean;
	can_confirm_resolution: boolean;
	can_object_resolution: boolean;
	can_object_rejection: boolean;
	can_manage: boolean;
}

export interface ReportDetailResponse {
	id: string;
	title: string;
	description: string;
	category_id: string;
	category_name: string;
	category_is_sensitive: boolean;
	location_id: string;
	location_name: string;
	visibility: Visibility;
	status: ReportStatus;
	priority: Priority;
	sla_due_at: string;
	sla: SlaSummary;
	is_duplicate: boolean;
	primary_report_id: string | null;
	is_deleted_by_student: boolean;
	created_at: string;
	updated_at: string;
	status_changed_at: string;
	reporter_id?: string;
	reporter_name?: string;
	reporter_username?: string;
	rejection_reason?: string;
	is_owner: boolean;
	attachments: AttachmentDto[];
	status_history: StatusHistoryDto[];
	messages: MessageDto[];
	resolutions: ResolutionDto[];
	objections: ObjectionDto[];
	change_history: ChangeHistoryDto[];
	permissions: ReportPermissions;
}

export interface NotificationItem {
	id: string;
	event_type: string;
	title: string;
	body: string;
	link_url: string | null;
	report_id: string | null;
	is_read: boolean;
	created_at: string;
}

export interface NotificationListResponse {
	items: NotificationItem[];
	unread_count: number;
}

export interface FaqGuideItem {
	id: string;
	kind: 'faq' | 'guide';
	audience: 'student' | 'admin' | 'all';
	title: string;
	content: string;
	sort_order: number;
	is_published: boolean;
	updated_at: string;
}

export interface BucketCount {
	label: string;
	count: number;
}

export interface WatchlistReportItem {
	id: string;
	title: string;
	status: ReportStatus;
	priority: Priority;
	sla_due_at: string;
	category_name: string;
	location_name: string;
	created_at: string;
	is_duplicate: boolean;
	is_read_by_admin: boolean;
}

export interface AdminStatsResponse {
	definition_note: string;
	total_reports: number;
	primary_reports: number;
	duplicate_reports: number;
	soft_deleted_reports: number;
	waiting: number;
	reviewed: number;
	in_progress: number;
	resolved: number;
	rejected: number;
	emergency_open: number;
	overdue_open: number;
	near_due_open: number;
	completion_rate_pct: number;
	sla_compliance_pct: number;
	avg_response_hours: number | null;
	avg_resolution_hours: number | null;
	trend_period: string;
	trend: BucketCount[];
	by_location: BucketCount[];
	by_category: BucketCount[];
	by_priority: BucketCount[];
	recent_reports: WatchlistReportItem[];
	urgent_and_overdue: WatchlistReportItem[];
}

export interface RoleCountRow {
	role: Role;
	is_active: boolean;
	count: number;
}

export interface LatestBackupSummary {
	id: string;
	backup_type: string;
	result: 'running' | 'success' | 'failed';
	integrity_status: 'pending' | 'verified' | 'failed';
	started_at: string;
	finished_at: string | null;
	size_bytes: number | null;
}

export interface RecentAuditSummary {
	id: string;
	actor_username: string | null;
	action: string;
	target_type: string;
	result: string;
	created_at: string;
}

export interface SuperadminOverviewResponse {
	operational: AdminStatsResponse;
	users_by_role: RoleCountRow[];
	latest_backup: LatestBackupSummary | null;
	recent_audits: RecentAuditSummary[];
}

export interface AdminUserItem {
	id: string;
	username: string;
	name: string;
	role: Role;
	is_active: boolean;
	must_change_password: boolean;
	failed_login_attempts: number;
	locked_until: string | null;
	last_login_at: string | null;
	created_at: string;
}

export interface CategoryAdminItem extends CategoryItem {
	report_count: number;
}

export interface LocationAdminItem extends LocationItem {
	report_count: number;
}

export interface SlaHoursConfig {
	darurat: number;
	tinggi: number;
	sedang: number;
	rendah: number;
}

export interface AppSettings {
	app_name: string;
	school_name: string;
	sla_hours: SlaHoursConfig;
	upload_max_photos: number;
	upload_max_file_mb: number;
	resolution_confirm_hours: number;
	edit_window_hours: number;
	notifications_enabled: boolean;
	lockout_max_attempts: number;
	lockout_duration_minutes: number;
	backup_retention_days: number;
}

export interface AuditLogItem {
	id: string;
	actor_id: string | null;
	actor_username: string | null;
	actor_role: string | null;
	action: string;
	target_type: string;
	target_id: string | null;
	result: string;
	ip_address: string | null;
	metadata: Record<string, unknown>;
	created_at: string;
}

export interface FullChangeHistoryItem {
	id: string;
	report_id: string;
	report_title: string;
	field_name: string;
	before_value: unknown;
	after_value: unknown;
	actor_username: string | null;
	actor_role: string;
	change_type: string;
	created_at: string;
}

export interface BackupRecordItem {
	id: string;
	backup_type: string;
	started_at: string;
	finished_at: string | null;
	result: 'running' | 'success' | 'failed';
	integrity_status: 'pending' | 'verified' | 'failed';
	storage_ref: string | null;
	size_bytes: number | null;
	checksum_sha256: string | null;
	notes: string | null;
	created_at: string;
}
