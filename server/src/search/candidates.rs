use chrono::NaiveDate;

use super::model::{Candidate, SearchKind};
use crate::chores::model::Chore;
use crate::inventory::model::{Item, Place};
use crate::meal_plans::model::MealPlan;
use crate::members::model::{Member, Role};
use crate::notes::model::ConversationNote;
use crate::shopping::model::{ShoppingEntry, ShoppingSection};

const DETAIL_SEPARATOR: &str = " · ";
const SHORT_DAY: &str = "%a %-d %b";

pub fn item_candidate(item: &Item) -> Candidate {
    let amount = format!("{} {}", item.quantity, item.unit);
    let detail = details(&[place_name(item.place), amount.trim()]);
    candidate(SearchKind::Item, &item.id, &item.name, detail)
}

pub fn shopping_candidate(entry: &ShoppingEntry) -> Candidate {
    let section = match entry.section {
        ShoppingSection::Everyday => "Everyday",
        ShoppingSection::MealPrep => "Meal prep",
    };
    candidate(
        SearchKind::Shopping,
        &entry.id,
        &entry.name,
        details(&["Shopping", section]),
    )
}

pub fn chore_candidate(chore: &Chore, people: &[Member]) -> Candidate {
    let when = chore
        .starts_at
        .map_or("Not planned yet".to_string(), |starts_at| {
            short_day(starts_at.date())
        });
    let who = people
        .iter()
        .find(|person| chore.assignee_id.as_deref() == Some(person.id.as_str()))
        .map(|person| person.name.as_str());
    let mut parts = vec!["Chore", when.as_str()];
    parts.extend(who);
    candidate(SearchKind::Chore, &chore.id, &chore.title, details(&parts))
}

pub fn meal_plan_candidates(plan: &MealPlan) -> Vec<Candidate> {
    let dishes = format!("{} dishes", plan.meals.len());
    let whole_plan = candidate(
        SearchKind::MealPlan,
        &plan.id,
        &plan.title,
        details(&["Meal plan", &dishes]),
    );
    let meals = plan.meals.iter().map(|meal| Candidate {
        parent_id: Some(plan.id.clone()),
        ..candidate(
            SearchKind::Meal,
            &meal.id,
            &meal.dish,
            details(&["Meal", &short_day(meal.day), &plan.title]),
        )
    });
    std::iter::once(whole_plan).chain(meals).collect()
}

pub fn note_candidate(note: &ConversationNote) -> Candidate {
    let from = format!("from {}", note.member_name);
    candidate(
        SearchKind::Note,
        &note.id,
        &note.summary,
        details(&["Note", &from]),
    )
}

pub fn person_candidate(person: &Member) -> Candidate {
    let role = match person.role {
        Role::Owner => "Owner",
        Role::Member => "Member",
    };
    candidate(
        SearchKind::Person,
        &person.id,
        &person.name,
        details(&["Person", role]),
    )
}

fn place_name(place: Place) -> &'static str {
    match place {
        Place::Fridge => "Fridge",
        Place::Freezer => "Freezer",
        Place::Pantry => "Pantry",
        Place::House => "House",
    }
}

fn short_day(day: NaiveDate) -> String {
    day.format(SHORT_DAY).to_string()
}

fn details(parts: &[&str]) -> String {
    parts.join(DETAIL_SEPARATOR)
}

fn candidate(kind: SearchKind, id: &str, title: &str, detail: String) -> Candidate {
    Candidate {
        kind,
        id: id.to_string(),
        title: title.to_string(),
        detail,
        parent_id: None,
    }
}
