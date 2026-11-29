mod test_login;
mod test_logout;
mod test_register;
mod test_validate;
mod utils;

/// Clean up
///
/// Stop and delete all containers created by testcontainers
#[cfg(test)]
#[dtor::dtor(unsafe)]
fn after_test() {
    use test_utils::cleanup;

    cleanup();
}
