# Delete, clear and edit: missing user stories (7 Dec 2026)

Every story works the same in the app and through an agent (MCP). Bulk or destructive ones ask first and can be undone.

## Trips
1. As a planner, I can delete a trip we no longer need, after a confirm, and undo it. Guests lose access at once. (Agents had `delete_trip`; the app had no button, and it couldn't be undone.)
2. As a planner, I can rename a trip or change its dates. (Agents had `change_trip`; the app had no way.)

## Inventory
3. As anyone, I can remove one item, with Undo. (Agents had `remove_item`; the app had no button.)
4. As anyone, I can clear a whole place (fridge, freezer, pantry or house) in one tap, after a confirm, and undo it. New: `clear_place`.
5. As anyone, I can edit an item: its name, where it lives (move milk to the freezer), unit, use-by and "low at". New: `change_item`.

## Shopping
6. As anyone, I can take one thing off the shopping list without marking it bought, with Undo. New: `remove_from_shopping_list`.
7. As anyone, I can clear the shopping list, one section or all of it, after a confirm, and undo it. New: `clear_shopping_list`. (Bought things already drop off the list on their own.)

## Chores
8. As anyone, I can edit a chore: title, who, how often, when, minutes. (Agents had `change_chore`; the app had no way.)
9. As anyone, I can delete a chore, with Undo. (Agents had `remove_chore`; the app had no button.)

## Meal plans
10. As anyone, I can cancel a meal plan, after a confirm, and undo it. (Agents had `cancel_meal_plan`; the app had no button.)

## Notes from agents
11. As anyone, I can clear one agent note, or all of them, from Today, with Undo. New: `clear_agent_notes`.

## Undo for bulk changes
12. One Undo puts back everything a clear removed. Agents pass every change id to `undo_change`.

## Already there (checked)
Saved food (free it, used it), feedback (delete), trip entries (remove with undo), trip guests (remove, leave), reminders (cancel, restore), Talk chats (forget), household (leave, delete, remove a person).

## Not in this app
Receipts live in Coordinate Plus, not this repo: handled separately.
