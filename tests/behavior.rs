//! The meta contract as a wire and as Datom text, through its public API.

use meta_signal_belief_nexus::{
    ConfigurationRefusal, ConfigurationRevision, ConfigureRequest, ConfiguredState, Input, Invalid,
    Output, PositiveInteger, Readiness, RetentionPolicy, Set, SettingAddress, SettingName,
};
use rkyv::rancor::Error;
use signal::{ByteViewable, Restorable, Signal, Signalizable};
use signal_belief_nexus::ExecutablePath;

fn git() -> Set {
    Set::GitExecutable(ExecutablePath("/run/current-system/sw/bin/git".into()))
}

fn configure(set: Set) -> Input {
    Input::Configure(ConfigureRequest {
        configuration_revision_option: Some(ConfigurationRevision(3)),
        set,
    })
}

fn configured(set: Set) -> Output {
    Output::Configured(ConfiguredState {
        set,
        configuration_revision: ConfigurationRevision(4),
        readiness: Readiness::Awaiting(vec![
            SettingAddress {
                setting_name: SettingName::MetaPeers,
                setting_key_option: None,
            },
            SettingAddress {
                setting_name: SettingName::GitExecutable,
                setting_key_option: None,
            },
        ]),
    })
}

fn caller() -> translator::Caller {
    translator::Caller {
        process_id: translator::ProcessId(42),
        user_id: translator::UserId(1000),
    }
}

fn refused() -> Output {
    Output::ConfigureRefused(ConfigurationRefusal::NotAuthorized(caller()))
}

fn invalid() -> Output {
    Output::ConfigureRefused(ConfigurationRefusal::Invalid(Invalid {
        setting_address: SettingAddress {
            setting_name: SettingName::SubscriberCapacity,
            setting_key_option: None,
        },
        string: "must be positive".into(),
    }))
}

#[test]
fn queries_and_responses_restore_through_validated_signal() {
    for set in [
        Set::SubscriberCapacity(64),
        Set::RetentionPolicy(RetentionPolicy::KeepPrevious(PositiveInteger(3))),
        git(),
    ] {
        let query = configure(set.clone());
        let archived = query.signalize().expect("archive query");
        assert_eq!(
            Signal::<Input>::from(archived.bytes().to_vec())
                .restore()
                .unwrap(),
            query
        );
        let response = configured(set);
        let archived = response.signalize().expect("archive response");
        assert_eq!(
            Signal::<Output>::from(archived.bytes().to_vec())
                .restore()
                .unwrap(),
            response
        );
    }
    for refusal in [refused(), invalid()] {
        let archived = refusal.signalize().expect("archive refusal");
        assert_eq!(
            Signal::<Output>::from(archived.bytes().to_vec())
                .restore()
                .unwrap(),
            refusal
        );
    }
}

#[test]
fn the_generated_observe_operation_answers_with_the_current_configuration() {
    use meta_signal_belief_nexus::{Answerable, Answering, CurrentConfiguration};

    struct Reading(CurrentConfiguration);

    impl Answering for Reading {
        fn configure(&self, _: &ConfigureRequest) -> Result<ConfiguredState, Output> {
            Err(refused())
        }

        fn observe(&self) -> Result<CurrentConfiguration, Output> {
            Ok(self.0.clone())
        }
    }

    let current = CurrentConfiguration {
        configuration_revision: ConfigurationRevision(4),
        set_vector: vec![Set::SubscriberCapacity(211)],
        readiness: Readiness::Ready,
    };
    assert_eq!(
        Input::Observe.answer(&Reading(current.clone())),
        Output::Observed(current)
    );
}

#[test]
fn scalar_wrappers_archive_to_the_bytes_of_plain_scalars() {
    let new = rkyv::to_bytes::<Error>(&PositiveInteger(3)).expect("archive wrapper");
    let old = rkyv::to_bytes::<Error>(&3_i64).expect("archive plain");
    assert_eq!(new.as_slice(), old.as_slice());
}

#[cfg(feature = "datom")]
mod text {
    use super::*;
    use datom_codec::{Actualizing, Budget as ReadBudget, Composing, Datomizable, Potential};
    use meta_signal_belief_nexus::CurrentConfiguration;
    use protos::{Protosizable, ReaderBudget, Textualizable};

    fn written<T: Datomizable>(value: &T) -> String {
        value.datomize(Vec::new()).protosize().textualize()
    }

    fn read<T: Composing>(text: &str) -> T {
        let mut budget = ReadBudget {
            remaining: 4096,
            reader: ReaderBudget::try_from(4096usize).unwrap(),
            depth: 0,
            maximum_depth: 64,
        };
        Potential::<T>::from(text)
            .actualize(&mut budget)
            .expect("read the datom text")
    }

    #[test]
    fn queries_and_responses_round_trip_through_text() {
        for set in [
            Set::SubscriberCapacity(64),
            Set::RetentionPolicy(RetentionPolicy::KeepPrevious(PositiveInteger(3))),
            git(),
        ] {
            let query = configure(set.clone());
            let text = written(&query);
            assert_eq!(read::<Input>(&text), query);
            assert_eq!(written(&read::<Input>(&text)), text);
            let response = configured(set);
            assert_eq!(read::<Output>(&written(&response)), response);
        }
    }

    #[test]
    fn the_configures_metaflow_writes_are_read_as_they_were() {
        assert_eq!(
            read::<Input>("Configure.{ None SubscriberCapacity.211 }"),
            Input::Configure(ConfigureRequest {
                configuration_revision_option: None,
                set: Set::SubscriberCapacity(211),
            })
        );
        assert_eq!(read::<Input>("Observe"), Input::Observe);
        let observed = Output::Observed(CurrentConfiguration {
            configuration_revision: ConfigurationRevision(3),
            set_vector: vec![Set::SubscriberCapacity(2), git()],
            readiness: Readiness::Ready,
        });
        assert_eq!(read::<Output>(&written(&observed)), observed);
        let peer = translator::PeerBinding {
            peer_id: translator::PeerId("flow".into()),
            peer_identity: translator::PeerIdentity {
                user_id: translator::UserId(1000),
                process_id: translator::ProcessId(42),
            },
        };
        assert_eq!(
            read::<Input>("Configure.{ None PeerBinding.{ flow { 1000 42 } } }"),
            Input::Configure(ConfigureRequest {
                configuration_revision_option: None,
                set: Set::PeerBinding(peer),
            })
        );
        assert_eq!(
            read::<Input>("Configure.{ None RemovePeer.flow }"),
            Input::Configure(ConfigureRequest {
                configuration_revision_option: None,
                set: Set::RemovePeer(translator::PeerId("flow".into())),
            })
        );
    }

    #[test]
    fn keeper_is_absent_from_both_meta_replies() {
        let set = Set::SubscriberCapacity(211);
        assert_eq!(
            read::<Output>("Configured.{ SubscriberCapacity.211 4 Awaiting.[ { MetaPeers None } { GitExecutable None } ] }"),
            configured(set)
        );
        assert_eq!(
            read::<Output>(
                "ConfigureRefused.Invalid.{ { SubscriberCapacity None } «must be positive» }"
            ),
            invalid()
        );
    }

    #[test]
    fn translator_identity_in_a_refusal_round_trips_through_text() {
        assert_eq!(read::<Output>(&written(&refused())), refused());
    }

    #[test]
    fn scalar_wrappers_write_the_text_of_plain_scalars() {
        assert_eq!(written(&PositiveInteger(3)), written(&3_i64));
        assert_eq!(
            read::<PositiveInteger>(&written(&3_i64)),
            PositiveInteger(3)
        );
    }

    #[test]
    fn the_previous_transport_settings_are_not_configuration() {
        for set in [
            "NexusFrameCapacity.128",
            "NexusTransportTimeout.5",
            "NexusSocket./run/example",
            "MetaNexusSocket./run/meta-example",
            "CallTimeout.5",
            "OutputLimit.128",
            "TextBudget.{ 128 4 }",
            "TranslatorFrameCapacity.128",
            "TranslatorTransportTimeout.5",
        ] {
            let mut budget = ReadBudget {
                remaining: 4096,
                reader: ReaderBudget::try_from(4096usize).unwrap(),
                depth: 0,
                maximum_depth: 64,
            };
            assert!(
                Potential::<Input>::from(format!("Configure.{{ None {set} }}").as_str())
                    .actualize(&mut budget)
                    .is_err(),
                "{set}"
            );
        }
    }
}
