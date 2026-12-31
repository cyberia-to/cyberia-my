# Browser domain-neuron profile

This console retains the cyberia.my domain, cyber HRP, existing entropy store,
ADR-036 canonical body, signature fields and local signal sequence keys. The
native ID is mudra's unchanged H(compressed public key). The existing browser
account is an identity-only consumer; it acquires no neuron VM, task key or
second CellId. A UI word/signal/building ID remains content or application data.

The original signal kernel is present in both cyberia-my checkouts. Compatibility
fixtures pin the domain output of mudra on hemera 0.4.
VERIFY delegates to the same pure stored-envelope verifier used by migration
readers: canonical body hash, pubkey/address binding and exact ADR-036 signature.
The storage keys and the account seed are never rewritten.

hemera 0.4 changed the output of every hash (the owner, 2026-12-31: migrate to
the new addresses). The same seed now derives another key and another address,
and every word takes another particle. `src/rehash.rs` brings a returning
browser over before the first page reads the store: words are renamed, links
follow them, and signals whose old signature stands are signed again by the new
neuron. A signal whose signature does not stand is left as it is. A signed offer
keeps the neuron, key and signature it was signed with and takes only its new
particle; ADR-036 signatures rest on SHA-256, so they outlive the change. A store
that does not parse is left untouched, and the words and signals as hemera 0.3
left them are kept once under `cyberia_words_hemera_0_3` and
`cyberia_signals_hemera_0_3` before the first write.

Existing browser localStorage remains that legacy app profile; it is not a claim
of the native BBG task host or robot registry UI being embedded into this app.
