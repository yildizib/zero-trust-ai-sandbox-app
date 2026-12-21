//! Acceptance tests of the OpenAI-compatible adapter (E02-T03).
#![allow(non_snake_case)] // criterion IDs in test names

use ports_model::{StreamError, StreamEvent, ToolCall};
use providers::openai::StreamParser;

fn parse(raw: &str) -> Vec<StreamEvent> {
    let mut parser = StreamParser::new();
    let mut events = parser.feed(raw.as_bytes());
    events.extend(parser.finish());
    events
}

fn parse_byte_by_byte(raw: &str) -> Vec<StreamEvent> {
    let mut parser = StreamParser::new();
    let mut events = Vec::new();
    for byte in raw.as_bytes() {
        events.extend(parser.feed(std::slice::from_ref(byte)));
    }
    events.extend(parser.finish());
    events
}

fn text(part: &str) -> StreamEvent {
    StreamEvent::Text(part.to_owned())
}

const TEXT_STREAM: &str = concat!(
    "data: {\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"\"},\"finish_reason\":null}]}\n\n",
    "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Hel\"},\"finish_reason\":null}]}\n\n",
    ": a comment line that is ignored\n\n",
    "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"lo\"},\"finish_reason\":null}]}\n\n",
    "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
    "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":12,\"completion_tokens\":2,\"total_tokens\":14}}\n\n",
    "data: [DONE]\n\n",
);

#[test]
fn E02_C7_a_recorded_stream_becomes_text_parts_usage_and_an_end_event() {
    assert_eq!(
        parse(TEXT_STREAM),
        vec![
            text("Hel"),
            text("lo"),
            StreamEvent::Usage {
                tokens_in: 12,
                tokens_out: 2
            },
            StreamEvent::End,
        ]
    );
}

#[test]
fn E02_C7_the_result_does_not_depend_on_how_the_bytes_arrive() {
    assert_eq!(parse_byte_by_byte(TEXT_STREAM), parse(TEXT_STREAM));
    let crlf = TEXT_STREAM.replace('\n', "\r\n");
    assert_eq!(parse(&crlf), parse(TEXT_STREAM));
}

#[test]
fn E02_C7_a_multibyte_character_cut_between_two_reads_is_kept() {
    let raw = "data: {\"choices\":[{\"delta\":{\"content\":\"ç\"}}]}\n\ndata: [DONE]\n\n";
    assert_eq!(parse_byte_by_byte(raw), vec![text("ç"), StreamEvent::End]);
}

const TOOL_STREAM: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"content\":\"Let me look.\"}}]}\n\n",
    "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_1\",\"type\":\"function\",\"function\":{\"name\":\"read_file\",\"arguments\":\"\"}}]}}]}\n\n",
    "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"{\\\"pa\"}}]}}]}\n\n",
    "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":1,\"id\":\"call_2\",\"type\":\"function\",\"function\":{\"name\":\"list\",\"arguments\":\"{}\"}}]}}]}\n\n",
    "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"th\\\":\\\"a.txt\\\"}\"}}]}}]}\n\n",
    "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n",
    "data: [DONE]\n\n",
);

#[test]
fn E02_C8_a_tool_call_in_several_parts_becomes_one_call() {
    let events = parse(TOOL_STREAM);
    assert_eq!(
        events,
        vec![
            text("Let me look."),
            StreamEvent::ToolCall(ToolCall {
                id: "call_1".to_owned(),
                name: "read_file".to_owned(),
                arguments: "{\"path\":\"a.txt\"}".to_owned(),
            }),
            StreamEvent::ToolCall(ToolCall {
                id: "call_2".to_owned(),
                name: "list".to_owned(),
                arguments: "{}".to_owned(),
            }),
            StreamEvent::End,
        ]
    );
    assert_eq!(parse_byte_by_byte(TOOL_STREAM), events);
}

#[test]
fn E02_C8_a_call_without_arguments_gets_an_empty_object() {
    let raw = concat!(
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c\",\"function\":{\"name\":\"now\"}}]}}]}\n\n",
        "data: [DONE]\n\n",
    );
    assert_eq!(
        parse(raw),
        vec![
            StreamEvent::ToolCall(ToolCall {
                id: "c".to_owned(),
                name: "now".to_owned(),
                arguments: "{}".to_owned(),
            }),
            StreamEvent::End,
        ]
    );
}

#[test]
fn E02_C9_a_line_that_is_not_json_gives_an_error_event_and_nothing_after_it() {
    let raw = "data: {\"choices\":[{\"delta\":{\"content\":\"a\"}}]}\n\ndata: {not json\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"b\"}}]}\n\ndata: [DONE]\n\n";
    assert_eq!(
        parse(raw),
        vec![text("a"), StreamEvent::Failed(StreamError::Malformed)]
    );
}

#[test]
fn E02_C9_a_stream_cut_before_the_end_marker_gives_an_error_event() {
    let cut = TEXT_STREAM.split("data: [DONE]").next().unwrap();
    let events = parse(cut);
    assert_eq!(events.last(), Some(&StreamEvent::Failed(StreamError::Cut)));
    assert!(!events.contains(&StreamEvent::End));
    // Half a line at the end counts as cut as well.
    let half = "data: {\"choices\":[{\"delta\":{\"content\":\"a\"";
    assert_eq!(parse(half), vec![StreamEvent::Failed(StreamError::Cut)]);
}

#[test]
fn E02_C9_tool_call_arguments_that_are_not_json_are_an_error() {
    let raw = concat!(
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c\",\"function\":{\"name\":\"f\",\"arguments\":\"{\\\"a\"}}]}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n",
        "data: [DONE]\n\n",
    );
    assert_eq!(
        parse(raw),
        vec![StreamEvent::Failed(StreamError::Malformed)]
    );
}

#[test]
fn E02_C9_a_tool_call_without_a_name_or_id_is_an_error() {
    let raw = concat!(
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"{}\"}}]}}]}\n\n",
        "data: [DONE]\n\n",
    );
    assert_eq!(
        parse(raw),
        vec![StreamEvent::Failed(StreamError::Malformed)]
    );
}

#[test]
fn E02_C9_bytes_that_are_not_text_and_errors_of_the_service_do_not_crash() {
    let mut parser = StreamParser::new();
    let mut events = parser.feed(b"data: \xff\xfe\n\n");
    events.extend(parser.finish());
    assert_eq!(events, vec![StreamEvent::Failed(StreamError::Malformed)]);

    let raw = "data: {\"error\":{\"message\":\"model not found\"}}\n\n";
    assert_eq!(parse(raw), vec![StreamEvent::Failed(StreamError::Reported)]);
}

#[test]
fn E02_C9_after_an_error_later_input_is_ignored() {
    let mut parser = StreamParser::new();
    assert_eq!(
        parser.feed(b"data: nope\n\n"),
        vec![StreamEvent::Failed(StreamError::Malformed)]
    );
    assert!(parser.feed(b"data: [DONE]\n\n").is_empty());
    assert!(parser.finish().is_empty());
}
