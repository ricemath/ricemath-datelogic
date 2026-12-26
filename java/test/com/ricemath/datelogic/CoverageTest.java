package com.ricemath.datelogic;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.HashSet;
import java.util.Set;

/**
 * Given each function of docs/language-surface.md, when the coverage test runs, then java/ has it, or the
 * page java/README.md names it with the reason.
 */
public final class CoverageTest {
    private CoverageTest() {}

    private static String camel(String cName) {
        final String[] parts = cName.replaceFirst("^rm_datelogic_", "").split("_");
        final StringBuilder b = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return b.toString();
    }

    /**
     * Runs the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        final String readme = Support.read("java/README.md");
        final Set<String> methods = new HashSet<>();
        for (Method m : Datelogic.class.getDeclaredMethods()) {
            if (Modifier.isPublic(m.getModifiers()) && Modifier.isStatic(m.getModifiers())) {
                methods.add(m.getName());
            }
        }
        int rows = 0;
        int named = 0;
        for (String line : Support.read("docs/language-surface.md").split("\n")) {
            if (!line.startsWith("| `")) {
                continue;
            }
            final String[] cells = line.strip().replaceAll("^\\||\\|$", "").split("\\|");
            for (int i = 0; i < cells.length; i++) {
                cells[i] = cells[i].strip();
            }
            final String path = cells[0].replace("`", "");
            rows++;
            if (cells.length >= 5) {
                final String name = camel(cells[1].replace("`", ""));
                Support.check(methods.contains(name), "Datelogic has no method " + name);
                Support.check(readme.contains("`" + name + "("), "java/README.md does not list " + name);
            } else {
                final String reason = cells[1];
                Support.check(readme.contains("- `" + path + "`: " + reason), "page lacks the reason of " + path);
                Support.check(!reason.toLowerCase().matches(".*(not written yet|todo|later).*"), "bad reason: " + path);
                named++;
            }
        }
        Support.check(rows > 250, "rows: " + rows);
        System.out.println("CoverageTest: " + rows + " rows, " + (rows - named) + " in Java, " + named + " named with a reason");
    }
}
