use serde::{Deserialize, Serialize};

mod error;
pub use error::Error;

/// All the content of a CV, as edited by the user and injected into templates.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CvData {
    /// Schema version of the stored data.
    pub version: u32,

    /// Full name of the person.
    pub name: String,
    /// Professional title shown under the name.
    pub title: Option<String>,
    /// Short summary of the person.
    pub description: Option<String>,

    /// Age as displayed on the CV, as free text.
    pub age_display: Option<String>,
    /// City or region of residence.
    pub location: Option<String>,
    /// Contact email address.
    pub email: Option<String>,
    /// Contact phone number, as free text.
    pub phonenumber: Option<String>,
    /// Labeled external links such as a portfolio or a social profile.
    pub links: Vec<Link>,

    /// Projects worth showcasing.
    pub projects: Vec<Project>,
    /// Work experience entries.
    pub experience: Vec<Experience>,
    /// Education entries.
    pub education: Vec<Education>,
    /// Technical skills, grouped by category.
    pub hard_skills: Vec<SkillGroup>,
    /// Interpersonal skills.
    pub soft_skills: Vec<String>,
    /// Spoken languages with a proficiency level.
    pub languages: Vec<LanguageSkill>,
    /// Hobbies and interests.
    pub hobbies: Vec<String>,
}

impl CvData {
    /// Current version of the CV data schema.
    pub const MODEL_VERSION: u32 = 1;

    /// Creates an empty CV holding only the given name.
    pub fn new(name: String) -> Self {
        Self {
            version: Self::MODEL_VERSION,
            name,
            title: None,
            description: None,
            age_display: None,
            location: None,
            email: None,
            phonenumber: None,
            links: Vec::new(),
            projects: Vec::new(),
            experience: Vec::new(),
            education: Vec::new(),
            hard_skills: Vec::new(),
            soft_skills: Vec::new(),
            languages: Vec::new(),
            hobbies: Vec::new(),
        }
    }

    pub(crate) fn content_hash(&self) -> Result<blake3::Hash, Error> {
        Ok(blake3::hash(&serde_json::to_vec(self)?))
    }

    pub(crate) fn to_bytes(&self) -> Result<Vec<u8>, Error> {
        Ok(serde_json::to_vec(self)?)
    }

    pub(crate) fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        Ok(serde_json::from_slice(bytes)?)
    }
}

/// A labeled external link.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    /// Text displayed for the link.
    pub label: String,
    /// Target address of the link.
    pub url: String,
}

/// A period of time, ongoing when it has no end.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DateRange {
    /// Beginning of the period.
    pub start: YearMonth,
    /// End of the period, or `None` if it is ongoing.
    pub end: Option<YearMonth>,
}

/// A year with an optional month.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct YearMonth {
    /// Calendar year, where 0 means no date.
    pub year: u16,
    /// Month of the year, if known.
    pub month: Option<u8>,
}

/// A project worth showcasing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    /// Name of the project.
    pub title: String,
    /// Period during which the project was worked on.
    pub date: DateRange,
    /// What the project is and what was built.
    pub description: String,
    /// Skills and technologies used in the project.
    pub used_skills: Vec<String>,
}

/// A work experience entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experience {
    /// Role held.
    pub title: String,
    /// Name of the employer.
    pub company: String,
    /// Period of employment.
    pub date: DateRange,
    /// Skills and technologies used in the role.
    #[serde(default)]
    pub used_skills: Vec<String>,
}

/// An education entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Education {
    /// Name of the degree or course.
    pub title: String,
    /// Period of study.
    pub date: DateRange,
    /// Details about the education.
    pub description: String,
}

/// A named group of related skills.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillGroup {
    /// Name of the group.
    pub category: String,
    /// Skills belonging to the group.
    pub items: Vec<String>,
}

/// A spoken language and its proficiency.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageSkill {
    /// Name of the language.
    pub name: String,
    /// Proficiency level, as free text.
    pub level: String,
}
