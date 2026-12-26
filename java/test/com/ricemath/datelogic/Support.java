package com.ricemath.datelogic;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Objects;

/** Helpers of the test programs. */
final class Support {
    private Support() {}

    /** The repository folder: the system property {@code repo}, or the current folder. */
    static Path repo() {
        return Path.of(System.getProperty("repo", ".")).toAbsolutePath();
    }

    /** The text of a file of the repository. */
    static String read(String relative) {
        try {
            return Files.readString(repo().resolve(relative), StandardCharsets.UTF_8);
        } catch (IOException e) {
            throw new IllegalStateException(e);
        }
    }

    /** Fails the program when the condition is false. */
    static void check(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    /** Fails the program when the two values differ. */
    static void equal(Object expected, Object actual, String message) {
        if (!Objects.equals(expected, actual)) {
            throw new AssertionError(message + ": expected " + expected + " but got " + actual);
        }
    }

    /** Runs the code and returns the error that it throws; fails when it throws none. */
    static DatelogicException rejected(Runnable code, String message) {
        try {
            code.run();
        } catch (DatelogicException e) {
            return e;
        }
        throw new AssertionError(message + ": no error");
    }
}
