use std::sync::LazyLock;

use super::finding::find_topics;
use super::model::{
    HelpAnswer, HelpContents, HelpGuide, HelpSection, HelpTopic, SectionContents, TopicHeading,
};
use crate::coordinate::Coordinate;

const TOUR: &str = "A 5-step beginner tour opens in the app under Help, then Start the tour.";
const NO_MATCH: &str = "No help topic matches. Say so plainly rather than guess, and offer to send the person's question as feedback with send_feedback.";
const SOME_MATCHES: &str = "Closest topics first. Answer from their steps in plain words.";

static FREE_HELP: LazyLock<HelpGuide> = LazyLock::new(|| {
    serde_json::from_str(include_str!("help_guide.json")).expect("help_guide.json is valid")
});

fn heading(topic: &HelpTopic) -> TopicHeading {
    TopicHeading {
        id: topic.id.clone(),
        title: topic.title.clone(),
        summary: topic.summary.clone(),
    }
}

fn contents_of(section: &HelpSection) -> SectionContents {
    SectionContents {
        title: section.title.clone(),
        topics: section.topics.iter().map(heading).collect(),
    }
}

impl Coordinate {
    pub fn help_sections(&self) -> Vec<HelpSection> {
        let mut sections = FREE_HELP.sections.clone();
        sections.extend(self.add_ons.help_sections());
        sections
    }

    pub fn help_contents(&self) -> HelpContents {
        HelpContents {
            tour: TOUR.into(),
            sections: self.help_sections().iter().map(contents_of).collect(),
        }
    }

    pub fn help_about(&self, question: &str) -> HelpAnswer {
        let topics: Vec<HelpTopic> = self
            .help_sections()
            .into_iter()
            .flat_map(|section| section.topics)
            .collect();
        if let Some(topic) = topics.iter().find(|topic| topic.id == question.trim()) {
            return HelpAnswer::Topic {
                topic: topic.clone(),
            };
        }
        let matches = find_topics(&topics, question);
        let note = if matches.is_empty() {
            NO_MATCH
        } else {
            SOME_MATCHES
        };
        HelpAnswer::Matches {
            matches,
            note: note.into(),
        }
    }
}
