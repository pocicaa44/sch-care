use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Student,
    Admin,
    Superadmin,
}

impl Role {
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Student => "student",
            Role::Admin => "admin",
            Role::Superadmin => "superadmin",
        }
    }

    pub fn is_staff(&self) -> bool {
        matches!(self, Role::Admin | Role::Superadmin)
    }

    pub fn is_superadmin(&self) -> bool {
        matches!(self, Role::Superadmin)
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Role {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "student" => Ok(Role::Student),
            "admin" => Ok(Role::Admin),
            "superadmin" => Ok(Role::Superadmin),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ReportStatus {
    Menunggu,
    Ditinjau,
    Diproses,
    Selesai,
    Ditolak,
}

impl ReportStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ReportStatus::Menunggu => "menunggu",
            ReportStatus::Ditinjau => "ditinjau",
            ReportStatus::Diproses => "diproses",
            ReportStatus::Selesai => "selesai",
            ReportStatus::Ditolak => "ditolak",
        }
    }

    pub fn label_id(&self) -> &'static str {
        match self {
            ReportStatus::Menunggu => "Menunggu",
            ReportStatus::Ditinjau => "Ditinjau",
            ReportStatus::Diproses => "Diproses",
            ReportStatus::Selesai => "Selesai",
            ReportStatus::Ditolak => "Ditolak",
        }
    }

    pub fn is_closed(&self) -> bool {
        matches!(self, ReportStatus::Selesai | ReportStatus::Ditolak)
    }
}

impl FromStr for ReportStatus {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "menunggu" => Ok(ReportStatus::Menunggu),
            "ditinjau" => Ok(ReportStatus::Ditinjau),
            "diproses" => Ok(ReportStatus::Diproses),
            "selesai" => Ok(ReportStatus::Selesai),
            "ditolak" => Ok(ReportStatus::Ditolak),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    Public,
    Private,
}

impl Visibility {
    pub fn as_str(&self) -> &'static str {
        match self {
            Visibility::Public => "public",
            Visibility::Private => "private",
        }
    }
}

impl FromStr for Visibility {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "public" => Ok(Visibility::Public),
            "private" => Ok(Visibility::Private),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Rendah,
    Sedang,
    Tinggi,
    Darurat,
}

impl Priority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Priority::Rendah => "rendah",
            Priority::Sedang => "sedang",
            Priority::Tinggi => "tinggi",
            Priority::Darurat => "darurat",
        }
    }

    pub fn label_id(&self) -> &'static str {
        match self {
            Priority::Rendah => "Rendah",
            Priority::Sedang => "Sedang",
            Priority::Tinggi => "Tinggi",
            Priority::Darurat => "Darurat",
        }
    }

    pub fn rank(&self) -> i16 {
        match self {
            Priority::Darurat => 4,
            Priority::Tinggi => 3,
            Priority::Sedang => 2,
            Priority::Rendah => 1,
        }
    }
}

impl FromStr for Priority {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "rendah" => Ok(Priority::Rendah),
            "sedang" => Ok(Priority::Sedang),
            "tinggi" => Ok(Priority::Tinggi),
            "darurat" => Ok(Priority::Darurat),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ObjectionType {
    Resolution,
    Rejection,
}

impl ObjectionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ObjectionType::Resolution => "resolution",
            ObjectionType::Rejection => "rejection",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SlaHoursConfig {
    pub darurat: i64,
    pub tinggi: i64,
    pub sedang: i64,
    pub rendah: i64,
}

impl Default for SlaHoursConfig {
    fn default() -> Self {
        Self {
            darurat: 24,
            tinggi: 72,
            sedang: 168,
            rendah: 336,
        }
    }
}

impl SlaHoursConfig {
    pub fn hours_for(&self, priority: Priority) -> i64 {
        match priority {
            Priority::Darurat => self.darurat,
            Priority::Tinggi => self.tinggi,
            Priority::Sedang => self.sedang,
            Priority::Rendah => self.rendah,
        }
    }
}

pub fn resolve_visibility(requested: Visibility, category_is_sensitive: bool) -> Visibility {
    if category_is_sensitive {
        Visibility::Private
    } else {
        requested
    }
}
