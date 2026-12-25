import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.nio.file.Files;
import java.nio.charset.StandardCharsets;

/** The example of java/README.md runs, and its output is the output shown on the page. */
public final class PageExampleTest {
    private PageExampleTest() {}

    public static void main(String[] args) throws Exception {
        String readme = Check.text("java/README.md");
        PrintStream saved = System.out;
        ByteArrayOutputStream buf = new ByteArrayOutputStream();
        System.setOut(new PrintStream(buf, true, StandardCharsets.UTF_8));
        try {
            Quickstart.main(new String[0]);
        } finally {
            System.setOut(saved);
        }
        String shown = buf.toString(StandardCharsets.UTF_8);
        Check.that(shown.contains("[-5.0, 10.0]"), "the product is shown: " + shown);
        Check.that(readme.contains("```text\n" + shown + "```"), "java/README.md shows this output:\n" + shown);
        for (String line : Files.readAllLines(Check.repo("java/src/test/java/Quickstart.java"))) {
            String t = line.trim();
            if (t.startsWith("double[] product") || t.startsWith("Algebras.inverse")) {
                Check.that(readme.contains(t), "java/README.md shows the line: " + t);
            }
        }
        buf.reset();
        System.setOut(new PrintStream(buf, true, StandardCharsets.UTF_8));
        try {
            OctExample.main(new String[0]);
        } finally {
            System.setOut(saved);
        }
        String octShown = buf.toString(StandardCharsets.UTF_8);
        Check.that(octShown.contains("zero divisor true"), "the zero divisor is shown: " + octShown);
        Check.that(readme.contains("```text\n" + octShown + "```"), "java/README.md shows this output:\n" + octShown);
        Check.finish("PageExampleTest");
    }
}
