use terraria_core::ids::ItemId;
use terraria_items::prelude::{sell_item_from_slot, Inventory, Item, ItemRegistry};

#[test]
fn registered_furnace_and_arrow_values_pay_their_retail_sell_prices() {
    let registry = ItemRegistry::new();
    for (id, stack, unit_price) in [
        (33, 2, 60),
        (39, 1, 20),
        (40, 25, 1),
        (41, 10, 2),
        (47, 20, 8),
        (51, 10, 20),
        (655, 1, 20),
        (923, 1, 20),
        (5322, 2, 10000),
    ] {
        let definition = registry.get(ItemId(id)).unwrap();
        assert_eq!(definition.rare, if id == 5322 { 1 } else { 0 });
        let mut inventory = Inventory::new();
        inventory.slots[0] = Item::new(ItemId(id), stack);
        let paid = sell_item_from_slot(&mut inventory, 0, definition.value).unwrap();
        assert_eq!(paid, i64::from(stack * unit_price));
        assert_eq!(inventory.total_copper_wealth(), paid);
        assert!(inventory.slots[0].is_empty());
    }
}
