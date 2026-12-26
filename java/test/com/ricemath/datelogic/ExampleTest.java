package com.ricemath.datelogic;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Given the example of java/README.md, when it runs, then its output is the output on the page. */
public final class ExampleTest {
    private ExampleTest() {}

    private static String block(String readme, String title) {
        final Matcher m = Pattern.compile("## " + title + "\n\n```[a-z]*\n(.*?)```", Pattern.DOTALL).matcher(readme);
        Support.check(m.find(), "no block " + title);
        return m.group(1);
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws IOException when a file cannot be written
     * @throws InterruptedException when the run is stopped
     */
    public static void main(String[] args) throws IOException, InterruptedException {
        final String readme = Support.read("java/README.md");
        final Path dir = Files.createTempDirectory("datelogic-example");
        final Path source = dir.resolve("Example.java");
        Files.writeString(source, block(readme, "Example"), StandardCharsets.UTF_8);
        final Path java = Path.of(System.getProperty("java.home"), "bin", "java");
        final ProcessBuilder pb = new ProcessBuilder(java.toString(), "--enable-native-access=ALL-UNNAMED",
                "-cp", System.getProperty("java.class.path"),
                "-Dricemath.datelogic.library=" + System.getProperty("ricemath.datelogic.library"),
                source.toString());
        pb.redirectErrorStream(true);
        final Process p = pb.start();
        final String out = new String(p.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        Support.equal(0, p.waitFor(), "the example failed: " + out);
        Support.equal(block(readme, "Output"), out, "output of the example");
        Files.delete(source);
        Files.delete(dir);
        System.out.println("ExampleTest: ok");
    }
}
