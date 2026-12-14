//! What a session says it landed, as its record keeps it.

use serde::{Deserialize, Serialize};

/// Something a session landed: a change merged, or an item of its plan done.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Landing {
    /// When, as an RFC 3339 instant.
    pub at: String,
    /// What landed, by the name its own place gives it, such as
    /// `mycelium#81` or a plan's item.
    #[serde(rename = "ref")]
    pub reference: String,
    /// What it is, in one plain line.
    pub what: String,
    /// What it means to the person, when it means something to them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::mesh::session;
    use crate::store::Presence;

    /// What a node reads of the `landings` a session on another machine
    /// says in its presence, each as its record writes it.
    fn read(landings: &Value) -> Vec<Value> {
        let body = json!({"session": "02b2", "addresses": ["TERN01"], "landings": landings,
            "at": "2026-12-14T07:10:00Z"});
        let far = Presence {
            lives: true,
            unreachable_since: None,
            elsewhere: Some("osprey".to_owned()),
            session: "02b2".to_owned(),
            body: body.into(),
        };
        let read = session(&far, "gull").expect("a presence reads");
        let written = |landing| serde_json::to_value(landing).expect("a landing writes");
        read.landings.iter().map(written).collect()
    }

    /// An approving review as a session says it landed, `approval` as it
    /// says that.
    fn approved(approval: &Value) -> Value {
        json!({"at": "2026-12-14T07:00:00.000Z", "ref": "harbour/tide#12",
            "what": "Approved harbour/tide#12", "approval": approval})
    }

    /// The approval a session says of a review it posted, with all it may say
    /// before it is taken back.
    fn review() -> Value {
        json!({"change": "https://forge.test/harbour/tide/pull/12", "author": "wren",
            "review": "4410", "on": "read wren's change and say what you find"})
    }

    #[test]
    fn a_landing_with_no_approval_reads_and_is_written_as_it_was_said() {
        let merged = json!({"at": "2026-12-14T06:00:00.000Z", "ref": "harbour/tide#11",
            "what": "Merged harbour/tide#11", "person": "The tide table reads by the hour."});
        let done = json!({"at": "2026-12-14T05:00:00.000Z", "ref": "PLAN-1#3",
            "what": "Item 3 done"});
        assert_eq!(
            read(&json!([merged, done])),
            [merged, done],
            "a landing that is no approval says nothing of one, not even that it has none"
        );
    }

    #[test]
    fn an_approval_comes_out_of_a_presence_whole() {
        let said = approved(&review());
        assert_eq!(
            read(&json!([said])),
            [said],
            "a landing that is an approval says its approval, each field as said"
        );
    }

    #[test]
    fn an_approval_taken_back_says_when_and_how_under_the_same_ref_and_time() {
        let mut back = review();
        back["withdrawn"] = json!({"at": "2026-12-14T07:05:00.000Z", "how": "dismissed"});
        let said = approved(&back);
        assert_eq!(
            read(&json!([said])),
            [said],
            "the same landing said again, taken back, reads as taken back"
        );
    }

    #[test]
    fn the_line_an_approval_went_on_is_cut_at_200_letters() {
        let mut long = review();
        long["on"] = json!("é".repeat(250));
        let read = read(&json!([approved(&long)]));
        assert_eq!(
            read[0]["approval"]["on"],
            json!("é".repeat(200)),
            "a longer line is cut where its 200th letter ends, never within one"
        );
    }

    #[test]
    fn a_landing_whose_approval_cant_be_read_is_left_out() {
        let mut half_back = review();
        half_back["withdrawn"] = json!({"at": "2026-12-14T07:05:00.000Z"});
        let wrong = [
            json!("yes"),
            json!({}),
            json!({"change": ""}),
            json!({"change": "harbour/tide#12", "review": 4410}),
            half_back,
        ];
        for approval in wrong {
            assert_eq!(
                read(&json!([approved(&approval)])),
                [] as [Value; 0],
                "{approval} is no approval, so its landing is none: read without it, it \
                 would stand as a change the session merged"
            );
        }
    }
}
