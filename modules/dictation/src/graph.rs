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
        self.of_type("PipeWire:Interface:Node")
            .filter(|(_, node)| {
                calls::records(
                    node,
                    calls::client_of(node).and_then(|c| self.objects.get(&c)),
                )
            })
            .map(|(id, _)| id)
            .min()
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
        let feeding = self.feeding(call);
        let from = feeding
            .iter()
            .filter_map(|port| self.objects.get(port))
            .filter_map(|port| port["info"]["props"]["node.id"].as_u64())
            .filter_map(|owner| self.objects.get(&owner))
            .filter_map(|owner| owner["info"]["props"]["node.name"].as_str())
            .map(str::to_owned)
            .collect();
        Some((program, from))
    }

    /// The microphones recorded from now, by node name: devices' own
    /// sources, running, that something running other than
    /// noise-cancelled records from, and never a filter's source or a
    /// noise-cancelled twin. Running alone doesn't say so, since
    /// noise-cancelled's own capture keeps a microphone running for as
    /// long as it's heard: on 8 December a call fell back to the
    /// laptop's microphone for two seconds as the MV7 dropped off USB,
    /// and it was heard for the 41 minutes the call went on.
    pub fn microphones_recorded(&self) -> BTreeSet<String> {
        let links = self.links();
        self.of_type("PipeWire:Interface:Node")
            .filter_map(|(id, node)| {
                let info = &node["info"];
                let props = &info["props"];
                let name = props["node.name"].as_str()?;
                let microphone = props["media.class"] == "Audio/Source"
                    && !props["device.id"].is_null()
                    && !name.starts_with(OURS);
                (microphone && info["state"] == "running" && self.recorded(id, &links))
                    .then(|| name.to_owned())
            })
            .collect()
    }

    /// Whether a node other than noise-cancelled's, running, records
    /// from `microphone`, by `links`: one a port of its is linked into.
    fn recorded(&self, microphone: u64, links: &[Link]) -> bool {
        let outputs = self.ports(microphone, "output");
        links
            .iter()
            .filter(|link| outputs.contains(&link.output))
            .filter_map(|link| self.objects.get(&link.input))
            .filter_map(|port| port["info"]["props"]["node.id"].as_u64())
            .filter_map(|recorder| self.objects.get(&recorder))
            .any(|recorder| {
                let info = &recorder["info"];
                let ours = info["props"]["node.name"]
                    .as_str()
                    .is_some_and(|name| name.starts_with(OURS));
                !ours && info["state"] == "running"
            })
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

    #[test]
    fn only_a_devices_own_source_recorded_from_is_a_microphone_recorded() {
        let mut graph = Graph::default();
        graph.take(&json!([
            source(30, "alsa_input.mv7", Some(70), "running"),
            source(31, "alsa_input.laptop", Some(71), "suspended"),
            source(32, "shure_mv7_voice", None, "running"),
            source(33, "noise-cancelled.alsa_input.mv7", Some(70), "running"),
        ]));
        for microphone in 30..=33 {
            graph.take(&recording(40 + microphone, microphone));
            graph.take(&json!([node(
                40 + microphone,
                "Stream/Input/Audio",
                "chrome",
                900,
                "running"
            )]));
        }
        assert_eq!(
            graph.microphones_recorded(),
            BTreeSet::from(["alsa_input.mv7".to_owned()]),
            "a suspended microphone, a filter's source or a twin was taken for one recorded"
        );
    }

    /// A noise-cancelled capture as pw-dump prints it, `state` as it runs.
    fn capture(id: u64, state: &str) -> Value {
        json!({
            "id": id, "type": "PipeWire:Interface:Node",
            "info": {"state": state, "props": {
                "media.class": "Stream/Input/Audio",
                "node.name": "noise-cancelled.alsa_input.laptop.capture",
            }},
        })
    }

    // 8 December: the laptop's microphone ran for a whole call because
    // noise-cancelled's own capture heard it, and was taken for the
    // call's.
    #[test]
    fn a_microphone_only_noise_cancelled_records_from_isnt_recorded() {
        let mut graph = Graph::default();
        graph.take(&json!([
            source(30, "alsa_input.laptop", Some(71), "running"),
            capture(50, "running"),
        ]));
        graph.take(&recording(50, 30));
        assert_eq!(
            graph.microphones_recorded(),
            BTreeSet::new(),
            "a microphone noise-cancelled alone hears was taken for one recorded from"
        );
        graph.take(&json!([node(
            40,
            "Stream/Input/Audio",
            "chrome",
            900,
            "running"
        )]));
        graph.take(&recording(40, 30));
        assert_eq!(
            graph.microphones_recorded(),
            BTreeSet::from(["alsa_input.laptop".to_owned()]),
            "a microphone a call records from beside noise-cancelled went unheard"
        );
    }

    #[test]
    fn a_microphone_wired_to_a_recorder_that_rests_isnt_recorded() {
        let mut graph = Graph::default();
        graph.take(&json!([
            source(30, "alsa_input.laptop", Some(71), "running"),
            node(40, "Stream/Input/Audio", "chrome", 900, "idle"),
        ]));
        graph.take(&recording(40, 30));
        assert_eq!(
            graph.microphones_recorded(),
            BTreeSet::new(),
            "a microphone a resting recorder is wired to was taken for one recorded from"
        );
        graph.take(&json!([{"id": 402, "info": null}]));
        graph.take(&json!([node(
            40,
            "Stream/Input/Audio",
            "chrome",
            900,
            "running"
        )]));
        assert_eq!(
            graph.microphones_recorded(),
            BTreeSet::new(),
            "a microphone no longer wired to its recorder was taken for one recorded from"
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
