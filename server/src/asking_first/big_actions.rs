use super::model::BigAction;

const LONGEST_THREAD_TITLE: usize = 60;

fn big_action(kind: &str, details: &str, to_do: String, words: String) -> BigAction {
    BigAction {
        kind: kind.to_string(),
        details: details.to_string(),
        to_do,
        words,
        cannot_be_undone: false,
    }
}

pub fn deleting_the_household(household_name: &str) -> BigAction {
    BigAction {
        cannot_be_undone: true,
        ..big_action(
            "delete_household",
            "",
            format!("delete {household_name}"),
            format!(
                "Everything in {household_name} is deleted for good: chores, inventory, shopping, trips and messages. This can't be undone."
            ),
        )
    }
}

pub fn downloading_a_backup(household_name: &str) -> BigAction {
    big_action(
        "download_backup",
        "",
        format!("download a backup of {household_name}"),
        "It gets a copy of everything in the household: chores, inventory, shopping, notes and the list of changes. No passwords, keys or emails are in it.".into(),
    )
}

pub fn restoring_a_backup(whole_backup: &str, things_added: usize) -> BigAction {
    let things = if things_added == 1 { "thing" } else { "things" };
    big_action(
        "restore_backup",
        whole_backup,
        format!("add back {things_added} {things} from a backup"),
        "Nothing already here is changed or deleted.".into(),
    )
}

pub fn making_an_owner(person_id: &str, person_name: &str) -> BigAction {
    BigAction {
        cannot_be_undone: true,
        ..big_action(
            "make_owner",
            person_id,
            format!("make {person_name} an owner"),
            "Owners can remove people, delete the household and download backups. You can't undo this from the app.".into(),
        )
    }
}

pub fn removing_a_person(person_id: &str, person_name: &str, household_name: &str) -> BigAction {
    big_action(
        "remove_person",
        person_id,
        format!("remove {person_name} from {household_name}"),
        format!(
            "{person_name} loses access straight away and their AI's key stops working. They can come back with a new invite."
        ),
    )
}

pub fn downloading_a_spreadsheet(list_name: &str) -> BigAction {
    big_action(
        "download_spreadsheet",
        list_name,
        format!("download the {list_name} list as a spreadsheet"),
        format!("It gets a copy of everything on the {list_name} list."),
    )
}

pub fn making_an_invite_link(household_name: &str) -> BigAction {
    big_action(
        "invite_link",
        "",
        "make an invite link".into(),
        format!(
            "Anyone who gets the link can join {household_name} until it's stopped or it runs out."
        ),
    )
}

pub fn making_a_join_code(household_name: &str) -> BigAction {
    big_action(
        "join_code",
        "",
        "make a new join code".into(),
        format!(
            "The old code stops working. Anyone who gets the new one can join {household_name} until it runs out."
        ),
    )
}

pub fn turning_on_paid_replies(thread_id: &str, thread_title: &str) -> BigAction {
    let short_title: String = thread_title.chars().take(LONGEST_THREAD_TITLE).collect();
    big_action(
        "paid_replies",
        thread_id,
        format!("turn on paid replies in “{short_title}”"),
        "Replies in this thread will cost money, up to each AI's daily limit.".into(),
    )
}

pub fn starting_a_paid_thread(thread_title: &str) -> BigAction {
    let short_title: String = thread_title.chars().take(LONGEST_THREAD_TITLE).collect();
    big_action(
        "paid_thread",
        thread_title,
        format!("start “{short_title}” with paid replies"),
        "Replies in this thread will cost money, up to each AI's daily limit.".into(),
    )
}
