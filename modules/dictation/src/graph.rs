//! PipeWire's graph as `pw-dump --monitor` prints it, a JSON array of the
//! whole graph and then one of each change, kept so a call's two sides can
//! be found in it: what the call app records from, and what it plays; and
//! which microphones are recorded from, for noise-cancelled to hear a call
//! that skips it.
//!
//! Each object pw-dump prints replaces the one held by its id, and one
//! printed with no info is gone.

use std::collections::{BTreeSet, HashMap};

use serde_json::Value;

use crate::microphone::OURS;

/// The graph's objects by id.
#[derive(Default, Debug)]
pub struct Graph {
    objects: HashMap<u64, Value>,
}

/// A link between two ports, by ids.
#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct Link {
    pub id: u64,
    pub output: u64,
    pub input: u64,
}

impl Graph {
    /// Takes in one of pw-dump's arrays.
    pub fn take(&mut self, array: &Value) {
        for object in array.as_array().into_iter().flatten() {
            let Some(id) = object["id"].as_u64() else {
                continue;
            };
            if object["info"].is_null() {
                self.objects.remove(&id);
            } else {
                self.objects.insert(id, object.clone());
            }
        }
    }

    fn of_type<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = (u64, &'a Value)> + 'a {
        self.objects
            .iter()
            .filter(move |(_, object)| object["type"] == kind)
            .map(|(id, object)| (*id, object))
    }

    /// The call app's recording, as modules/calls counts one: the lowest
    /// id, so the same one is found each time while several record.
    pub fn call(&self) -> Option<u64> {
        self.calls().into_iter().min()
    }

    /// Every call app's recording, as modules/calls counts one.
    fn calls(&self) -> Vec<u64> {
        self.of_type("PipeWire:Interface:Node")
            .filter(|(_, node)| {
                calls::records(
                    node,
                    calls::client_of(node).and_then(|c| self.objects.get(&c)),
                )
            })
            .map(|(id, _)| id)
            .collect()
    }

    /// The nodes `node` records from, each with its id: those a port of
    /// theirs is linked into it from.
    fn recorded_from(&self, node: u64) -> Vec<(u64, &Value)> {
        self.feeding(node)
            .iter()
            .filter_map(|port| self.objects.get(port))
            .filter_map(|port| port["info"]["props"]["node.id"].as_u64())
            .filter_map(|owner| Some((owner, self.objects.get(&owner)?)))
            .collect()
    }

    /// The call app's program and the nodes it records from, by name: a
    /// noise-cancelled twin, a microphone itself or a filter's source. None
    /// while no call records.
    pub fn call_records_from(&self) -> Option<(String, BTreeSet<String>)> {
        let call = self.call()?;
        let node = self.objects.get(&call)?;
        let program = calls::program(
            node,
            calls::client_of(node).and_then(|c| self.objects.get(&c)),
        );
        let from = self
            .recorded_from(call)
            .iter()
            .filter_map(|(_, owner)| owner["info"]["props"]["node.name"].as_str())
            .map(str::to_owned)
            .collect();
        Some((program, from))
    }

    /// The microphones the calls on record from, by node name: each
    /// device's own source, running, that a call's recording is linked
    /// from, itself or through a filter, as the MV7 is behind its voice
    /// filter, and never through a noise-cancelled twin, whose call is
    /// the twin's. Neither a microphone's running nor a recorder that
    /// is no call says a call records from it, since noise-cancelled's
    /// own capture keeps a microphone running, and a filter before it,
    /// for as long as it's heard: on 8 December a call fell back to the
    /// laptop's microphone for two seconds as the MV7 dropped off USB,
    /// and it was heard for the 41 minutes the call went on.
    pub fn calls_microphones(&self) -> BTreeSet<String> {
        let mut recorders = self.calls();
        let mut walked = BTreeSet::new();
        let mut microphones = BTreeSet::new();
        while let Some(recorder) = recorders.pop() {
            // A ring of filters is walked once.
            if !walked.insert(recorder) {
                continue;
            }
            for (id, from) in self.recorded_from(recorder) {
                let info = &from["info"];
                let props = &info["props"];
                let theirs = props["node.name"]
                    .as_str()
                    .filter(|name| !name.starts_with(OURS));
                let Some(name) = theirs else { continue };
                if props["media.class"] == "Audio/Source" && !props["device.id"].is_null() {
                    if info["state"] == "running" {
                        microphones.insert(name.to_owned());
                    }
                } else if let Some(group) = props["node.link-group"].as_str() {
                    recorders.extend(self.grouped(group).filter(|half| *half != id));
                }
            }
        }
        microphones
    }

    /// The nodes in the link group `group`, as a filter's two halves
    /// are: what it records with and the source it gives.
    fn grouped<'a>(&'a self, group: &'a str) -> impl Iterator<Item = u64> + 'a {
        self.of_type("PipeWire:Interface:Node")
            .filter(move |(_, node)| node["info"]["props"]["node.link-group"] == group)
            .map(|(id, _)| id)
    }

    /// The node named `name`, as a recorder of ours is.
    pub fn named(&self, name: &str) -> Option<u64> {
        self.of_type("PipeWire:Interface:Node")
            .find(|(_, node)| node["info"]["props"]["node.name"] == name)
            .map(|(id, _)| id)
    }

    /// Every link, by its ports.
    pub fn links(&self) -> Vec<Link> {
        self.of_type("PipeWire:Interface:Link")
            .filter_map(|(id, link)| {
                let info = &link["info"];
                Some(Link {
                    id,
                    output: info["output-port-id"].as_u64()?,
                    input: info["input-port-id"].as_u64()?,
                })
            })
            .collect()
    }

    /// A node's ports going `direction`, "input" or "output", leaving out a
    /// sink's monitor ports, which repeat what it plays.
    pub fn ports(&self, node: u64, direction: &str) -> Vec<u64> {
        let mut ports: Vec<u64> = self
            .of_type("PipeWire:Interface:Port")
            .filter(|(_, port)| {
                let info = &port["info"];
                info["direction"] == direction
                    && info["props"]["node.id"].as_u64() == Some(node)
                    && info["props"]["port.monitor"] != true
            })
            .map(|(id, _)| id)
            .collect();
        ports.sort_unstable();
        ports
    }

    /// The ports `node` records from: each output port linked into it.
    pub fn feeding(&self, node: u64) -> Vec<u64> {
        let inputs = self.ports(node, "input");
        let mut feeding: Vec<u64> = self
            .links()
            .into_iter()
            .filter(|link| inputs.contains(&link.input))
            .map(|link| link.output)
            .collect();
        feeding.sort_unstable();
        feeding.dedup();
        feeding
    }

    /// The output ports of what the program recording at `call` plays: the
    /// playback streams of its own process, or, where that process plays
    /// none, of its program, as a call app that plays from a helper process
    /// does. A notice or music, played by another program, isn't the call.
    pub fn playing(&self, call: u64) -> Vec<u64> {
        let Some(recording) = self.objects.get(&call) else {
            return Vec::new();
        };
        let props = &recording["info"]["props"];
        let streams = |key: &str| -> Vec<u64> {
            let wanted = &props[key];
            if wanted.is_null() {
                return Vec::new();
            }
            let mut ports: Vec<u64> = self
                .of_type("PipeWire:Interface:Node")
                .filter(|(_, node)| {
                    let theirs = &node["info"]["props"];
                    theirs["media.class"] == "Stream/Output/Audio" && theirs[key] == *wanted
                })
                .flat_map(|(id, _)| self.ports(id, "output"))
                .collect();
            ports.sort_unstable();
            ports
        };
        let own = streams("application.process.id");
        if own.is_empty() {
            streams("application.process.binary")
        } else {
            own
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn node(id: u64, class: &str, binary: &str, pid: u64, state: &str) -> Value {
        json!({
            "id": id, "type": "PipeWire:Interface:Node",
            "info": {"state": state, "props": {
                "media.class": class, "application.process.binary": binary,
                "application.process.id": pid, "node.name": format!("{binary}-{id}"),
            }},
        })
    }

    fn port(id: u64, node: u64, direction: &str) -> Value {
        json!({
            "id": id, "type": "PipeWire:Interface:Port",
            "info": {"direction": direction, "props": {"node.id": node}},
        })
    }

    fn link(id: u64, output: u64, input: u64) -> Value {
        json!({
            "id": id, "type": "PipeWire:Interface:Link",
            "info": {"output-port-id": output, "input-port-id": input},
        })
    }

    /// A headset, a call app recording from it and playing two streams, and
    /// a music player.
    fn desk() -> Graph {
        let mut graph = Graph::default();
        graph.take(&json!([
            node(30, "Audio/Source", "", 0, "running"),
            port(31, 30, "output"),
            port(32, 30, "output"),
            node(40, "Stream/Input/Audio", "chrome", 900, "running"),
            port(41, 40, "input"),
            port(42, 40, "input"),
            link(43, 31, 41),
            link(44, 32, 42),
            node(50, "Stream/Output/Audio", "chrome", 900, "running"),
            port(51, 50, "output"),
            port(52, 50, "output"),
            node(55, "Stream/Output/Audio", "chrome", 900, "running"),
            port(56, 55, "output"),
            node(60, "Stream/Output/Audio", "spotify", 700, "running"),
            port(61, 60, "output"),
        ]));
        graph
    }

    #[test]
    fn the_call_records_from_the_ports_linked_into_it() {
        let graph = desk();
        assert_eq!(graph.call(), Some(40));
        assert_eq!(graph.feeding(40), vec![31, 32]);
    }

    #[test]
    fn the_call_is_named_by_its_program_and_what_it_records_from() {
        assert_eq!(
            desk().call_records_from(),
            Some(("chrome".to_owned(), BTreeSet::from(["-30".to_owned()]))),
            "the call's program or the headset it records from went unnamed"
        );
        assert_eq!(
            Graph::default().call_records_from(),
            None,
            "a call was named with none on"
        );
    }

    #[test]
    fn the_call_plays_its_own_streams_and_not_anothers() {
        assert_eq!(desk().playing(40), vec![51, 52, 56]);
    }

    #[test]
    fn a_call_playing_from_another_process_is_matched_by_its_program() {
        let mut graph = Graph::default();
        graph.take(&json!([
            node(40, "Stream/Input/Audio", "zoom", 900, "running"),
            node(50, "Stream/Output/Audio", "zoom", 901, "running"),
            port(51, 50, "output"),
            node(60, "Stream/Output/Audio", "spotify", 700, "running"),
            port(61, 60, "output"),
        ]));
        assert_eq!(graph.playing(40), vec![51]);
    }

    #[test]
    fn what_goes_is_forgotten() {
        let mut graph = desk();
        graph.take(&json!([{"id": 44, "info": null}, {"id": 55, "info": null}]));
        assert_eq!(graph.feeding(40), vec![31]);
        assert_eq!(graph.links().len(), 1);
        graph.take(&json!([{"id": 40, "info": null}]));
        assert_eq!(graph.call(), None);
    }

    /// A source as pw-dump prints it: a device's when `device` is some.
    fn source(id: u64, name: &str, device: Option<u64>, state: &str) -> Value {
        json!({
            "id": id, "type": "PipeWire:Interface:Node",
            "info": {"state": state, "props": {
                "media.class": "Audio/Source", "node.name": name, "device.id": device,
            }},
        })
    }

    /// `recorder` recording from `microphone`'s one port, as pw-dump
    /// prints the wiring; the ports and the link take their ids from
    /// `recorder`'s.
    fn recording(recorder: u64, microphone: u64) -> Value {
        json!([
            port(recorder * 10, microphone, "output"),
            port(recorder * 10 + 1, recorder, "input"),
            link(recorder * 10 + 2, recorder * 10, recorder * 10 + 1),
        ])
    }

    /// Chrome recording at `id`, as a call does.
    fn chrome(id: u64) -> Value {
        node(id, "Stream/Input/Audio", "chrome", 900, "running")
    }

    /// `node` as one half of the filter `group`.
    fn half_of(mut node: Value, group: &str) -> Value {
        node["info"]["props"]["node.link-group"] = json!(group);
        node
    }

    fn names(microphones: &[&str]) -> BTreeSet<String> {
        microphones.iter().map(|&name| name.to_owned()).collect()
    }

    #[test]
    fn only_a_devices_own_source_running_is_a_calls_microphone() {
        let mut graph = Graph::default();
        graph.take(&json!([
            source(30, "alsa_input.mv7", Some(70), "running"),
            source(31, "alsa_input.laptop", Some(71), "suspended"),
            source(32, "a_filters_source", None, "running"),
            source(33, "noise-cancelled.alsa_input.mv7", Some(70), "running"),
        ]));
        for microphone in 30..=33 {
            graph.take(&recording(40 + microphone, microphone));
            graph.take(&json!([chrome(40 + microphone)]));
        }
        assert_eq!(
            graph.calls_microphones(),
            names(&["alsa_input.mv7"]),
            "a suspended microphone, a filter's source or a twin was taken for a call's"
        );
    }

    /// A noise-cancelled capture at `id` as pw-dump prints it.
    fn capture(id: u64) -> Value {
        json!({
            "id": id, "type": "PipeWire:Interface:Node",
            "info": {"state": "running", "props": {
                "media.class": "Stream/Input/Audio",
                "application.process.binary": "noise-cancelled",
                "node.name": "noise-cancelled.alsa_input.laptop.capture",
            }},
        })
    }

    // 8 December: the laptop's microphone ran for a whole call because
    // noise-cancelled's own capture heard it, and was taken for the
    // call's, which had gone back to the MV7.
    #[test]
    fn a_microphone_only_noise_cancelled_records_from_is_no_calls() {
        let mut graph = Graph::default();
        graph.take(&json!([
            source(30, "alsa_input.laptop", Some(71), "running"),
            source(31, "alsa_input.mv7", Some(70), "running"),
            capture(50),
            chrome(40),
        ]));
        graph.take(&recording(50, 30));
        graph.take(&recording(40, 31));
        assert_eq!(
            graph.calls_microphones(),
            names(&["alsa_input.mv7"]),
            "a microphone noise-cancelled alone hears was taken for the call's"
        );
        graph.take(&json!([chrome(41)]));
        graph.take(&recording(41, 30));
        assert_eq!(
            graph.calls_microphones(),
            names(&["alsa_input.laptop", "alsa_input.mv7"]),
            "a microphone a call records from beside noise-cancelled went unheard"
        );
    }

    // The shell's level meter and a recorder of its own are no calls, so
    // what they record from beside a call isn't the call's.
    #[test]
    fn a_microphone_a_recorder_that_is_no_call_records_from_is_no_calls() {
        let mut graph = Graph::default();
        graph.take(&json!([
            source(30, "alsa_input.laptop", Some(71), "running"),
            source(31, "alsa_input.mv7", Some(70), "running"),
            node(50, "Stream/Input/Audio", "quickshell", 800, "running"),
            node(51, "Stream/Input/Audio", "pw-record", 801, "running"),
            chrome(40),
        ]));
        graph.take(&recording(50, 30));
        graph.take(&recording(51, 30));
        graph.take(&recording(40, 31));
        assert_eq!(
            graph.calls_microphones(),
            names(&["alsa_input.mv7"]),
            "a microphone a level meter records from was taken for the call's"
        );
    }

    /// The MV7 behind its voice filter: the filter's capture records
    /// from the MV7, and what asks for the MV7 is given the filter's
    /// source, 32.
    fn behind_its_filter() -> Graph {
        let mut graph = Graph::default();
        let records = node(34, "Stream/Input/Audio", "pipewire", 1, "running");
        graph.take(&json!([
            source(30, "alsa_input.mv7", Some(70), "running"),
            source(31, "alsa_input.laptop", Some(71), "running"),
            half_of(source(32, "shure_mv7_voice", None, "running"), "voice"),
            half_of(records, "voice"),
            chrome(40),
            capture(50),
        ]));
        graph.take(&recording(34, 30));
        graph
    }

    #[test]
    fn a_call_through_a_filter_records_from_the_filters_microphone() {
        let mut graph = behind_its_filter();
        graph.take(&recording(40, 32));
        graph.take(&recording(50, 32));
        assert_eq!(
            graph.calls_microphones(),
            names(&["alsa_input.mv7"]),
            "the microphone behind the filter a call records from went unheard"
        );
    }

    // Noise-cancelled's capture is given the filter's source as well,
    // and keeps the filter recording from the MV7 once the call has
    // left it: that is no call's recording.
    #[test]
    fn a_filter_only_noise_cancelled_records_from_gives_no_calls_microphone() {
        let mut graph = behind_its_filter();
        graph.take(&recording(50, 32));
        graph.take(&recording(40, 31));
        assert_eq!(
            graph.calls_microphones(),
            names(&["alsa_input.laptop"]),
            "a filter our capture alone keeps running was taken for the call's"
        );
    }

    // A twin is one link group with its capture, as a filter is with
    // its own, and its call is the twin's: the walk stops at its name.
    #[test]
    fn a_twins_call_and_a_resting_recorder_record_from_no_microphone() {
        let ours = "noise-cancelled.alsa_input.laptop";
        let mut graph = Graph::default();
        graph.take(&json!([
            source(30, "alsa_input.laptop", Some(71), "running"),
            half_of(source(33, ours, None, "running"), ours),
            half_of(capture(50), ours),
            chrome(40),
        ]));
        graph.take(&recording(50, 30));
        graph.take(&recording(40, 33));
        assert_eq!(
            graph.calls_microphones(),
            BTreeSet::new(),
            "a twin's call was taken for one on the microphone the twin hears"
        );
        graph.take(&recording(40, 30));
        graph.take(&json!([node(
            40,
            "Stream/Input/Audio",
            "chrome",
            900,
            "idle"
        )]));
        assert_eq!(
            graph.calls_microphones(),
            BTreeSet::new(),
            "a microphone a resting recorder is wired to was taken for a call's"
        );
    }

    // Two filters that each record from the other's source are a ring:
    // the walk goes round it once, to the microphone the far one hears.
    #[test]
    fn a_ring_of_filters_is_walked_once_to_the_microphone_behind_it() {
        let mut graph = Graph::default();
        let records = |id| node(id, "Stream/Input/Audio", "pipewire", 1, "running");
        graph.take(&json!([
            half_of(source(60, "one", None, "running"), "one"),
            half_of(records(61), "one"),
            half_of(source(62, "other", None, "running"), "other"),
            half_of(records(63), "other"),
            chrome(40),
            source(30, "alsa_input.mv7", Some(70), "running"),
            port(700, 30, "output"),
            port(701, 63, "input"),
            link(702, 700, 701),
        ]));
        graph.take(&recording(61, 62));
        graph.take(&recording(63, 60));
        graph.take(&recording(40, 60));
        assert_eq!(
            graph.calls_microphones(),
            names(&["alsa_input.mv7"]),
            "the walk didn't go round a ring of filters to the microphone behind it"
        );
    }

    #[test]
    fn a_node_is_found_by_its_name_and_a_monitor_port_is_no_output() {
        let mut graph = desk();
        let mut monitor = port(33, 30, "output");
        monitor["info"]["props"]["port.monitor"] = json!(true);
        graph.take(&json!([monitor]));
        assert_eq!(graph.ports(30, "output"), vec![31, 32]);
        assert_eq!(graph.named("chrome-40"), Some(40));
        assert_eq!(graph.named("nobody"), None);
    }
}
