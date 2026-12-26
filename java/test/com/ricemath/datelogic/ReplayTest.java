package com.ricemath.datelogic;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Stream;

/**
 * Given scenarios of all families of spec/features/, when they are replayed, then each result is equal
 * to the Rust result (the adapter program target/debug/datelogic-adapter).
 */
public final class ReplayTest {
    private static final int MINIMUM = 300;
    private static final int PER_FILE = 12;
    private static final Pattern DATE =
            Pattern.compile("(?<!\\d)(\\d{4})-(\\d\\d)-(\\d\\d)(?: (\\d\\d):(\\d\\d):(\\d\\d))?");
    private static final Pattern RESULT = Pattern.compile("\\{\"completed\":(true|false)(?:,\"value\":(-?\\d+))?");
    private static final int PER_DATE = 6;

    private ReplayTest() {}

    /** One text for each plain scenario and one for each examples row (the rule of capi/tests/scenarios.rs). */
    static List<String> scenarioTexts(String text) {
        final List<String> out = new ArrayList<>();
        StringBuilder plain = null;
        boolean examples = false;
        boolean header = false;
        for (String line : text.split("\n")) {
            final String t = line.strip();
            final boolean starts = t.startsWith("Scenario Outline") || t.startsWith("Scenario Template")
                    || t.startsWith("Background") || t.startsWith("Feature");
            if (starts || t.startsWith("Scenario") || t.startsWith("Examples")) {
                if (plain != null) {
                    out.add(plain.toString());
                }
                plain = t.startsWith("Scenario") && !starts ? new StringBuilder() : null;
                examples = t.startsWith("Examples");
                header = false;
            } else if (examples && t.startsWith("|")) {
                if (header) {
                    out.add(t);
                }
                header = true;
            } else if (plain != null) {
                plain.append(t).append('\n');
            }
        }
        if (plain != null) {
            out.add(plain.toString());
        }
        return out;
    }

    /** The first date of the text with its clock, as six numbers, or null. */
    static long[] firstDate(String text) {
        final Matcher m = DATE.matcher(text);
        if (!m.find()) {
            return null;
        }
        final long[] f = new long[6];
        for (int i = 0; i < 6; i++) {
            f[i] = m.group(i + 1) == null ? 0 : Long.parseLong(m.group(i + 1));
        }
        return f;
    }

    private static String requests(List<long[]> dates) {
        final String[] names = {"leap-year", "days-in-month", "weekday", "day-number", "epoch-seconds", "validate-date"};
        final StringBuilder b = new StringBuilder("{\"family\":\"calendar\",\"requests\":[");
        for (long[] f : dates) {
            final String[] args = {"[" + f[0] + "]", "[" + f[0] + "," + f[1] + "]",
                "[[" + f[0] + "," + f[1] + "," + f[2] + "]]", "[[" + f[0] + "," + f[1] + "," + f[2] + "]]",
                "[[" + String.join(",", java.util.Arrays.stream(f).mapToObj(Long::toString).toList()) + "]]",
                "[[" + String.join(",", java.util.Arrays.stream(f).mapToObj(Long::toString).toList()) + "]]"};
            for (int i = 0; i < names.length; i++) {
                b.append(b.charAt(b.length() - 1) == '[' ? "" : ",");
                b.append("{\"op\":\"calendar.call\",\"function\":\"").append(names[i])
                        .append("\",\"profile\":\"calendar\",\"args\":").append(args[i]).append('}');
            }
        }
        return b.append("]}").toString();
    }

    private static String adapter(String body) throws IOException, InterruptedException {
        final Path in = Files.createTempFile("datelogic-replay", ".json");
        Files.writeString(in, body, StandardCharsets.UTF_8);
        final ProcessBuilder pb = new ProcessBuilder(Support.repo().resolve("target/debug/datelogic-adapter").toString());
        pb.redirectInput(in.toFile());
        pb.environment().clear();
        pb.environment().put("TZ", "Etc/UTC");
        pb.environment().put("LC_ALL", "C.UTF-8");
        final Process p = pb.start();
        final String out = new String(p.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        Support.check(p.waitFor() == 0, "the adapter failed");
        Files.delete(in);
        return out;
    }

    /** The Java result of one call: null when the library rejects it. */
    private static Long attempt(java.util.function.Supplier<Object> call) {
        try {
            final Object v = call.get();
            return v instanceof Boolean b ? (b ? 1L : 0L) : ((Number) v).longValue();
        } catch (DatelogicException e) {
            return null;
        }
    }

    private static List<Long> javaResults(long[] f) {
        final DateTime wide = new DateTime(f[0], (int) f[1], (int) f[2], (int) f[3], (int) f[4], (int) f[5]);
        return java.util.Arrays.asList(
                attempt(() -> Datelogic.calendarIsLeapYear(f[0])),
                attempt(() -> Datelogic.calendarDaysInMonth(f[0], f[1])),
                attempt(() -> Datelogic.calendarWeekday(f[0], f[1], f[2])),
                attempt(() -> Datelogic.calendarDayNumber(f[0], f[1], f[2])),
                attempt(() -> Datelogic.calendarEpochSeconds(wide)),
                attempt(() -> Datelogic.calendarIsValidDateTime(wide)));
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws Exception when a file or the adapter fails
     */
    public static void main(String[] args) throws Exception {
        final List<long[]> dates = new ArrayList<>();
        final Set<String> families = new HashSet<>();
        try (Stream<Path> files = Files.walk(Support.repo().resolve("spec/features"))) {
            for (Path path : files.filter(p -> p.toString().endsWith(".feature")).sorted().toList()) {
                int taken = 0;
                for (String text : scenarioTexts(Files.readString(path, StandardCharsets.UTF_8))) {
                    final long[] f = firstDate(text);
                    if (f != null && taken < PER_FILE) {
                        dates.add(f);
                        taken++;
                    }
                }
                if (taken > 0) {
                    families.add(path.getParent().getFileName().toString());
                }
            }
        }
        Support.check(dates.size() >= MINIMUM, "scenarios: " + dates.size());
        Support.check(families.size() >= 3, "families: " + families.size());
        final Matcher m = RESULT.matcher(adapter(requests(dates)));
        final List<Long> rust = new ArrayList<>();
        while (m.find()) {
            rust.add(m.group(1).equals("true") ? Long.valueOf(m.group(2)) : null);
        }
        Support.equal(dates.size() * PER_DATE, rust.size(), "number of Rust results");
        for (int i = 0; i < dates.size(); i++) {
            Support.equal(rust.subList(i * PER_DATE, (i + 1) * PER_DATE), javaResults(dates.get(i)),
                    "date " + java.util.Arrays.toString(dates.get(i)));
        }
        System.out.println("ReplayTest: " + dates.size() + " scenarios in " + families.size() + " families equal Rust");
    }
}
