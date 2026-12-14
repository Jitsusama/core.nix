//! Where every agent for a box at home begins.

use super::at_home;

#[test]
fn an_agent_for_a_box_at_home_takes_no_proxy() {
    let config = at_home().build();
    assert!(
        config.proxy().is_none(),
        "an agent for a box at home would go through {:?}",
        config.proxy()
    );
}
