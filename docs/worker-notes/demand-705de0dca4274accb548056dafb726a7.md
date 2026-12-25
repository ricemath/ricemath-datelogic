Plan: build, run tools/spec_enabled.sh DL-58, see failures, implement edge.session + fix calendar.
Plan: new adapter file src/bin/adapter/edge_session.rs for edge.session (family edge-calendar), delegating to library fns (calendar, week, lifecycle, navigation). Next: check lifecycle ValueItem set_field/zone handling, seek via navigation.
