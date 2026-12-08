use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpTopic {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub steps: Vec<String>,
    pub ask_your_ai: Vec<String>,
    pub place: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpSection {
    pub id: String,
    pub title: String,
    pub topics: Vec<HelpTopic>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpGuide {
    pub sections: Vec<HelpSection>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TopicHeading {
    pub id: String,
    pub title: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SectionContents {
    pub title: String,
    pub topics: Vec<TopicHeading>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HelpContents {
    pub tour: String,
    pub sections: Vec<SectionContents>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum HelpAnswer {
    Topic {
        topic: HelpTopic,
    },
    Matches {
        matches: Vec<HelpTopic>,
        note: String,
    },
}
