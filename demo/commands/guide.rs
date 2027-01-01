use ::feluqa::console::{
    CommandContext, CommandResult, output,
};

#[::feluqa::console::command(
    name = "guide",
    description = "Read the development guide"
)]
/// Show the sample guide.
fn guide(_: &mut CommandContext<'_>) -> CommandResult {
    output(
        "Development guide\n\n     Create a product.\n\
         \x20    Check the product sources.\n\
         \x20    Build and develop the product.",
    )
}
