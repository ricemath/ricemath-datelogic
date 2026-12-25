Plan: build, run tools/spec_enabled.sh DL-58, see failures, implement edge.session + fix calendar.
Plan: new adapter file src/bin/adapter/edge_session.rs for edge.session (family edge-calendar), delegating to library fns (calendar, week, lifecycle, navigation). Next: check lifecycle ValueItem set_field/zone handling, seek via navigation.
Wrote src/edge_calendar.rs (typed lib fns). Next: adapter edge_session.rs with settings Config, DateValue state, replace/navigate; register edge-calendar in table.rs.
869/951 pass after first adapter; fixing weeks-setting, repeated hour, fraction, seek
