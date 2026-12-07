use super::money_model::{Balances, Transfer};

pub fn split_evenly(total_cents: i64, sharers: &[String]) -> Vec<(String, i64)> {
    let mut everyone: Vec<String> = sharers.to_vec();
    everyone.sort();
    everyone.dedup();
    let Ok(count) = i64::try_from(everyone.len()) else {
        return Vec::new();
    };
    if count == 0 {
        return Vec::new();
    }
    let share = total_cents / count;
    let cents_left_over = total_cents % count;
    everyone
        .into_iter()
        .zip(0..)
        .map(|(person, place)| (person, share + i64::from(place < cents_left_over)))
        .collect()
}

pub fn balances(paid: &[(String, i64)], owed: &[(String, i64)]) -> Balances {
    let mut balances = Balances::new();
    for (person, cents) in paid {
        *balances.entry(person.clone()).or_default() += cents;
    }
    for (person, cents) in owed {
        *balances.entry(person.clone()).or_default() -= cents;
    }
    balances
}

fn largest_first(balances: &Balances, sign: i64) -> Vec<(String, i64)> {
    let mut people: Vec<(String, i64)> = balances
        .iter()
        .filter(|(_, cents)| cents.signum() == sign)
        .map(|(person, cents)| (person.clone(), cents.abs()))
        .collect();
    people.sort_by(|first, second| second.1.cmp(&first.1).then(first.0.cmp(&second.0)));
    people
}

pub fn settle_up(balances: &Balances) -> Vec<Transfer> {
    let mut owing = largest_first(balances, -1);
    let mut owed = largest_first(balances, 1);
    let mut transfers = Vec::new();
    let (mut debtor, mut creditor) = (0, 0);
    while debtor < owing.len() && creditor < owed.len() {
        let cents = owing[debtor].1.min(owed[creditor].1);
        transfers.push(Transfer {
            from: owing[debtor].0.clone(),
            to: owed[creditor].0.clone(),
            cents,
        });
        owing[debtor].1 -= cents;
        owed[creditor].1 -= cents;
        debtor += usize::from(owing[debtor].1 == 0);
        creditor += usize::from(owed[creditor].1 == 0);
    }
    transfers
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn people(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    fn transfer(from: &str, to: &str, cents: i64) -> Transfer {
        Transfer {
            from: from.into(),
            to: to.into(),
            cents,
        }
    }

    #[test]
    fn a_cost_split_four_ways_gives_everyone_the_same_share() {
        let shares = split_evenly(24_000, &people(&["alex", "priya", "sam", "tim"]));

        assert_eq!(
            shares.iter().map(|(_, cents)| *cents).collect::<Vec<_>>(),
            vec![6_000; 4]
        );
    }

    #[test]
    fn a_hundred_dollars_over_three_people_adds_back_up_to_a_hundred_dollars() {
        let shares = split_evenly(10_000, &people(&["sam", "alex", "tim"]));

        assert_eq!(
            shares,
            vec![
                ("alex".into(), 3_334),
                ("sam".into(), 3_333),
                ("tim".into(), 3_333)
            ]
        );
    }

    #[test]
    fn the_extra_cent_goes_to_the_same_person_whatever_order_they_were_picked_in() {
        let first = split_evenly(100, &people(&["tim", "alex", "sam"]));
        let second = split_evenly(100, &people(&["sam", "tim", "alex"]));

        assert_eq!(first, second);
    }

    #[test]
    fn nobody_sharing_a_cost_means_nobody_owes_for_it() {
        assert_eq!(split_evenly(5_000, &[]), vec![]);
    }

    #[test]
    fn someone_picked_twice_only_pays_one_share() {
        let shares = split_evenly(1_000, &people(&["sam", "sam"]));

        assert_eq!(shares, vec![("sam".into(), 1_000)]);
    }

    #[test]
    fn whoever_paid_more_than_their_share_is_owed_the_difference() {
        let paid = vec![
            ("tim".to_string(), 120_000),
            ("sam".to_string(), 24_000),
            ("priya".to_string(), 18_000),
        ];
        let owed = vec![
            ("tim".to_string(), 40_500),
            ("sam".to_string(), 40_500),
            ("priya".to_string(), 40_500),
            ("alex".to_string(), 40_500),
        ];

        let balances = balances(&paid, &owed);

        assert_eq!(
            balances,
            BTreeMap::from([
                ("alex".to_string(), -40_500),
                ("priya".to_string(), -22_500),
                ("sam".to_string(), -16_500),
                ("tim".to_string(), 79_500),
            ])
        );
    }

    #[test]
    fn settling_up_the_byron_weekend_takes_three_payments_to_tim() {
        let balances = BTreeMap::from([
            ("alex".to_string(), -40_500),
            ("priya".to_string(), -22_500),
            ("sam".to_string(), -16_500),
            ("tim".to_string(), 79_500),
        ]);

        assert_eq!(
            settle_up(&balances),
            vec![
                transfer("alex", "tim", 40_500),
                transfer("priya", "tim", 22_500),
                transfer("sam", "tim", 16_500),
            ]
        );
    }

    #[test]
    fn two_people_owed_money_are_each_paid_without_anyone_paying_twice() {
        let balances = BTreeMap::from([
            ("alex".to_string(), -9_000),
            ("sam".to_string(), 6_000),
            ("tim".to_string(), 3_000),
        ]);

        assert_eq!(
            settle_up(&balances),
            vec![
                transfer("alex", "sam", 6_000),
                transfer("alex", "tim", 3_000)
            ]
        );
    }

    #[test]
    fn when_everyone_is_square_there_is_nothing_to_settle() {
        let balances = BTreeMap::from([("alex".to_string(), 0), ("tim".to_string(), 0)]);

        assert_eq!(settle_up(&balances), vec![]);
    }
}
