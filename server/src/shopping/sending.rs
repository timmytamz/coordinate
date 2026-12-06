use super::aisle_sorting::{grouped_by_aisle, in_store_order};
use super::model::{LineToSend, ListToSend, PriceChange, SendingChoice, SentRecord, ShoppingEntry};
use crate::household::Household;
use crate::meal_plans::amounts::describe;
use crate::meal_plans::money::{checked_price, price_label, total_of};
use crate::members::model::Actor;
use crate::members::service::required_text;
use crate::platform::errors::HouseholdResult;

fn line_for(entry: &ShoppingEntry) -> LineToSend {
    LineToSend {
        entry_id: entry.id.clone(),
        name: entry.name.clone(),
        amount: entry
            .quantity
            .map(|quantity| describe(quantity, &entry.unit)),
        estimated_cost: entry.estimated_cost,
    }
}

fn written(line: &LineToSend) -> String {
    let named = match &line.amount {
        Some(amount) => format!("{}, {amount}", line.name),
        None => line.name.clone(),
    };
    match line.estimated_cost {
        Some(cost) => format!("{named} (about {})", price_label(cost)),
        None => named,
    }
}

fn written_under_aisle_headings(entries: Vec<ShoppingEntry>) -> String {
    grouped_by_aisle(entries)
        .iter()
        .map(|group| {
            let lines = group.entries.iter().map(|entry| written(&line_for(entry)));
            std::iter::once(group.name.to_string())
                .chain(lines)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

impl Household {
    pub async fn set_shopping_price(
        &self,
        actor: &Actor,
        entry_id: &str,
        change: PriceChange,
    ) -> HouseholdResult<ShoppingEntry> {
        let mut entry = self.shopping_entry(entry_id).await?;
        entry.estimated_cost = checked_price(change.estimated_cost)?;
        let summary = format!("Price of {} changed", entry.name);
        self.store_shopping_entry(actor, &entry, summary).await?;
        Ok(entry)
    }

    async fn entries_to_send(
        &self,
        meal_plan_id: Option<&str>,
    ) -> HouseholdResult<Vec<ShoppingEntry>> {
        if let Some(plan_id) = meal_plan_id {
            self.meal_plan(plan_id).await?;
        }
        Ok(self
            .shopping_list()
            .await?
            .into_iter()
            .filter(|entry| {
                meal_plan_id.is_none_or(|plan_id| entry.meal_plan_id.as_deref() == Some(plan_id))
            })
            .collect())
    }

    pub async fn shopping_list_to_send(
        &self,
        choice: SendingChoice,
    ) -> HouseholdResult<ListToSend> {
        let entries = in_store_order(self.entries_to_send(choice.meal_plan_id.as_deref()).await?);
        let items: Vec<LineToSend> = entries.iter().map(line_for).collect();
        let lines: Vec<String> = items.iter().map(written).collect();
        Ok(ListToSend {
            text: written_under_aisle_headings(entries),
            estimated_total: total_of(items.iter().filter_map(|line| line.estimated_cost)),
            unpriced_count: items
                .iter()
                .filter(|line| line.estimated_cost.is_none())
                .count(),
            lines,
            items,
        })
    }

    pub async fn mark_shopping_sent(
        &self,
        actor: &Actor,
        record: SentRecord,
    ) -> HouseholdResult<usize> {
        let to = required_text(&record.to, "Say where the list went, like Woolworths cart")?;
        let entries = self.entries_to_send(record.meal_plan_id.as_deref()).await?;
        let now = self.clock.now();
        for mut entry in entries.clone() {
            entry.sent_to = Some(to.clone());
            entry.sent_at = Some(now);
            let summary = format!("Sent {} to {to}", entry.name);
            self.store_shopping_entry(actor, &entry, summary).await?;
        }
        Ok(entries.len())
    }
}
