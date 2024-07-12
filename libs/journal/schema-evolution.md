# Journal schema-evolution submodule plan

Maintain schema ID, schema version and message type for every durable payload plus documented backward/forward compatibility. Readers preserve unknown optional fields where required and use explicit upcasters for supported historical forms; destructive in-place migration is forbidden.

A compatibility corpus includes records from every supported release and corrupt/unknown variants. CI proves current readers can restore old journals and that old supported readers receive only compatible output. Retention policy accounts for the promised multi-year read window.
