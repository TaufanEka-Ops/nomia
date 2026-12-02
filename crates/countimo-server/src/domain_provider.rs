use countimo_agent_core::StubDomainProvider;

/// Sub-Milestone 1C slot: Server-side `DomainProvider` adapter wiring for Phase 2/3 Flow Tools.
pub fn default_domain_provider() -> StubDomainProvider {
    StubDomainProvider
}
