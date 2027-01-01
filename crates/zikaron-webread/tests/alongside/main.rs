mod copied;
mod logs;
mod machine;
mod options;
mod reads;
mod rules;
mod sends;
mod tables;
mod world;

#[test]
fn hundreds_of_tables_answer_the_same_whatever_is_said_and_in_whatever_order() {
    tables::tables(30, false);
}
