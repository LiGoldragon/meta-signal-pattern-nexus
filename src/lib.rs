#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfigurationRevision(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SettingName {
    SubscriberCapacity,
    OrdinaryPeers,
    MetaPeers,
    HarnessLayouts,
    PlacementDefaults,
    GenerationRetention,
    GitExecutable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SettingKey {
    Harness(signal_belief_nexus::Harness),
    Kind(signal_belief_nexus::Kind),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SettingAddress {
    pub setting_name: SettingName,
    pub setting_key_option: core::option::Option<SettingKey>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Readiness {
    Awaiting(alloc::vec::Vec<SettingAddress>),
    Ready,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OwnedRoot(pub signal_belief_nexus::RelativePath);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct GenerationsDirectory(pub signal_belief_nexus::RelativePath);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CurrentLink(pub signal_belief_nexus::RelativePath);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SettingsFile(pub signal_belief_nexus::RelativePath);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct InstructionsSetting(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for InstructionsSetting {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct InstructionsFile(pub signal_belief_nexus::RelativePath);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SkillsDirectory(pub signal_belief_nexus::RelativePath);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PositiveInteger(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RetentionPolicy {
    KeepAll,
    KeepPrevious(PositiveInteger),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Layout {
    pub owned_root: OwnedRoot,
    pub generations_directory: GenerationsDirectory,
    pub current_link: CurrentLink,
    pub settings_file: SettingsFile,
    pub instructions_setting: InstructionsSetting,
    pub instructions_file: InstructionsFile,
    pub skills_directory: SkillsDirectory,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HarnessLayout {
    pub harness: signal_belief_nexus::Harness,
    pub layout: Layout,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PlacementDefault {
    pub kind: signal_belief_nexus::Kind,
    pub placement: signal_belief_nexus::Placement,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Set {
    SubscriberCapacity(i64),
    Peer(translator::PeerBinding),
    RemovePeer(translator::PeerId),
    MetaPeers(signal_belief_nexus::PeerList),
    HarnessLayout(HarnessLayout),
    PlacementDefault(PlacementDefault),
    GenerationRetention(RetentionPolicy),
    GitExecutable(signal_belief_nexus::ExecutablePath),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfigureRequest {
    pub configuration_revision_option: core::option::Option<ConfigurationRevision>,
    pub set: Set,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredState {
    pub set: Set,
    pub configuration_revision: ConfigurationRevision,
    pub readiness: Readiness,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CurrentConfiguration {
    pub configuration_revision: ConfigurationRevision,
    pub set_vector: alloc::vec::Vec<Set>,
    pub readiness: Readiness,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Invalid {
    pub setting_address: SettingAddress,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StaleRevision {
    pub configuration_revision_option: core::option::Option<ConfigurationRevision>,
    pub configuration_revision: ConfigurationRevision,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ConfigurationRefusal {
    Invalid(Invalid),
    StaleRevision(StaleRevision),
    NotAuthorized(translator::Caller),
    Unavailable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Configure(ConfigureRequest),
    Observe,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Configured(ConfiguredState),
    Observed(CurrentConfiguration),
    ConfigureRefused(ConfigurationRefusal),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn configure(
        &self,
        configure_request: &ConfigureRequest,
    ) -> core::result::Result<ConfiguredState, Output>;
    fn observe(&self) -> core::result::Result<CurrentConfiguration, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Configure(carried) => {
                nexus
                    .configure(carried)
                    .map_or_else(|refusal| refusal, Output::Configured)
            }
            Input::Observe => {
                nexus.observe().map_or_else(|refusal| refusal, Output::Observed)
            }
        }
    }
}
#[rustfmt::skip]
impl ::signal::Contracted for ConfigurationRevision {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3087865628204004785i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SettingName {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6261555291775569248i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SettingKey {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2317079207507786385i64),
        &[
            <::signal_belief_nexus::Harness as ::signal::Contracted>::CONTRACT_DIGEST,
            <::signal_belief_nexus::Kind as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SettingAddress {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1321556526727906549i64),
        &[
            <SettingName as ::signal::Contracted>::CONTRACT_DIGEST,
            <SettingKey as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Readiness {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(1671983244356951698i64),
        &[<SettingAddress as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for OwnedRoot {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4985066409701031184i64),
        &[<::signal_belief_nexus::RelativePath as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for GenerationsDirectory {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-9078907595126774323i64),
        &[<::signal_belief_nexus::RelativePath as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for CurrentLink {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1558059512158519328i64),
        &[<::signal_belief_nexus::RelativePath as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SettingsFile {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7649704954230574468i64),
        &[<::signal_belief_nexus::RelativePath as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for InstructionsSetting {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-4612404785096821128i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for InstructionsFile {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-8590722026806613460i64),
        &[<::signal_belief_nexus::RelativePath as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SkillsDirectory {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4902556876502752296i64),
        &[<::signal_belief_nexus::RelativePath as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for PositiveInteger {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1029819258024135475i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RetentionPolicy {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(593235777387843275i64),
        &[<PositiveInteger as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Layout {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5344442410429868354i64),
        &[
            <OwnedRoot as ::signal::Contracted>::CONTRACT_DIGEST,
            <GenerationsDirectory as ::signal::Contracted>::CONTRACT_DIGEST,
            <CurrentLink as ::signal::Contracted>::CONTRACT_DIGEST,
            <SettingsFile as ::signal::Contracted>::CONTRACT_DIGEST,
            <InstructionsSetting as ::signal::Contracted>::CONTRACT_DIGEST,
            <InstructionsFile as ::signal::Contracted>::CONTRACT_DIGEST,
            <SkillsDirectory as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for HarnessLayout {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(8071286006123484300i64),
        &[
            <::signal_belief_nexus::Harness as ::signal::Contracted>::CONTRACT_DIGEST,
            <Layout as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for PlacementDefault {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5387015964563030475i64),
        &[
            <::signal_belief_nexus::Kind as ::signal::Contracted>::CONTRACT_DIGEST,
            <::signal_belief_nexus::Placement as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Set {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(6861945979255051893i64),
        &[
            <::translator::PeerBinding as ::signal::Contracted>::CONTRACT_DIGEST,
            <::translator::PeerId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::signal_belief_nexus::PeerList as ::signal::Contracted>::CONTRACT_DIGEST,
            <HarnessLayout as ::signal::Contracted>::CONTRACT_DIGEST,
            <PlacementDefault as ::signal::Contracted>::CONTRACT_DIGEST,
            <RetentionPolicy as ::signal::Contracted>::CONTRACT_DIGEST,
            <::signal_belief_nexus::ExecutablePath as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ConfigureRequest {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5004208001469663117i64),
        &[
            <ConfigurationRevision as ::signal::Contracted>::CONTRACT_DIGEST,
            <Set as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ConfiguredState {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(6884766048213800034i64),
        &[
            <Set as ::signal::Contracted>::CONTRACT_DIGEST,
            <ConfigurationRevision as ::signal::Contracted>::CONTRACT_DIGEST,
            <Readiness as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for CurrentConfiguration {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4027610825069315127i64),
        &[
            <ConfigurationRevision as ::signal::Contracted>::CONTRACT_DIGEST,
            <Set as ::signal::Contracted>::CONTRACT_DIGEST,
            <Readiness as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Invalid {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(8942292022895872990i64),
        &[<SettingAddress as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for StaleRevision {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2678854437944127335i64),
        &[
            <ConfigurationRevision as ::signal::Contracted>::CONTRACT_DIGEST,
            <ConfigurationRevision as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ConfigurationRefusal {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7562598172157214746i64),
        &[
            <Invalid as ::signal::Contracted>::CONTRACT_DIGEST,
            <StaleRevision as ::signal::Contracted>::CONTRACT_DIGEST,
            <::translator::Caller as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(6504885778027073193i64),
        &[<ConfigureRequest as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = ::signal::Handshake::composed(
        <Input as ::signal::Contracted>::CONTRACT_DIGEST,
        &[<Output as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Output {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1407634330494297591i64),
        &[
            <ConfiguredState as ::signal::Contracted>::CONTRACT_DIGEST,
            <CurrentConfiguration as ::signal::Contracted>::CONTRACT_DIGEST,
            <ConfigurationRefusal as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
