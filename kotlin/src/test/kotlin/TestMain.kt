import com.ricemath.algebras.AlgebrasException
import com.ricemath.algebras.ErrorKind
import com.ricemath.algebras.kotlin.Algebras
import java.io.File
import java.lang.reflect.Method
import java.lang.reflect.Modifier

/** The tests of the Kotlin package. Run with the name of one test: coverage, replay, errors or page. */

private const val EPS = 2.220446049250313e-16
private val ROOT = File(System.getProperty("ricemath.repo", "."))
private val HEADERS = listOf(
    "capi/include/ricemath_algebras.h",
    "capi/include/ricemath_algebras_exact.h",
    "capi/include/ricemath_algebras_octonion.h",
)
private const val WRAPPER_DIR = "kotlin/src/main/kotlin/com/ricemath/algebras/kotlin"

private fun check(ok: Boolean, what: () -> String) {
    if (!ok) throw IllegalStateException(what())
}

private fun text(path: String): String = File(ROOT, path).readText()

private fun camel(snake: String): String {
    val parts = snake.split("_")
    return parts[0] + parts.drop(1).joinToString("") { p -> p.replaceFirstChar { it.uppercaseChar() } }
}

/** The name of the Java method that wraps a C function. */
private fun javaName(cName: String): String {
    val short = cName.removePrefix("rm_algebras_")
    if (short == "octonion_table_product") return "tableProduct"
    return camel(short.replace(Regex("^(cd_|division_)"), "").replace(Regex("_f32$"), ""))
}

private fun headerNames(): List<String> {
    val pattern = Regex("^[A-Za-z_][\\w *]*?\\b(rm_algebras_\\w+)\\(", RegexOption.MULTILINE)
    return HEADERS.flatMap { h -> pattern.findAll(text(h)).map { it.groupValues[1] }.toList() }
}

private fun wrapperText(): String =
    File(ROOT, WRAPPER_DIR).listFiles { f -> f.name.endsWith(".kt") }!!.sortedBy { it.name }
        .joinToString("\n") { it.readText() }

private fun tsvRows(): Map<String, String> =
    text("kotlin/not-in-this-package.tsv").lines().drop(1).filter { it.isNotBlank() }
        .associate { line -> line.substringBefore('\t') to line.substringAfter('\t') }

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty()) { "the C headers list no function" }
    val wrapper = wrapperText()
    val rows = tsvRows()
    val numberForms = text("capi/include/number_forms.inc")
    val page = text("kotlin/README.md")
    val missing = names.filter { c ->
        !wrapper.contains("JavaAlgebras.${javaName(c)}(") && c !in rows
    }
    check(missing.isEmpty()) { "no Kotlin call and no line in not-in-this-package.tsv for: $missing" }
    for ((c, reason) in rows) {
        check(c in names) { "not-in-this-package.tsv names $c, which no header declares" }
        check(reason.isNotBlank()) { "not-in-this-package.tsv has no reason for $c" }
        // Float overloads call the plain Java binding; the generated C forms have their own task.
        check(numberForms.contains("$c(") || !wrapper.contains("JavaAlgebras.${javaName(c)}(")) {
            "$c has a wrapper and a line in the list"
        }
        check(page.contains("`$c`")) { "the page does not name $c" }
    }
    println("coverage: ${names.size - rows.size} functions have a wrapper, ${rows.size} have a reason")
}

private fun num(s: String): Double = when (s) {
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    "nan" -> Double.NaN
    else -> s.toDouble()
}

private fun nums(s: String): DoubleArray =
    if (s == "-") DoubleArray(0) else s.split(";").map { num(it) }.toDoubleArray()

private fun sig(s: String): ByteArray {
    val g = s.substring(s.indexOf(':') + 1)
    return if (g.isEmpty()) ByteArray(0) else g.split(",").map { it.toByte() }.toByteArray()
}

private fun wrapperMethods(name: String): List<Method> =
    Algebras::class.java.declaredMethods.filter {
        it.name == name && Modifier.isPublic(it.modifiers) && !it.isSynthetic
    }

private fun replayValues(done: MutableSet<String>) {
    var rows = 0
    for (line in text("tests/fixtures/values.tsv").lines()) {
        if (line.isEmpty() || line.startsWith("#") || line.startsWith("function\t")) continue
        val f = line.split("\t")
        val id = "${f[0]}/${f[1]}"
        val m = wrapperMethods(camel(f[0])).firstOrNull() ?: error("no function ${f[0]}")
        val given = f[3].split("|")
        var next = 0
        val call = m.parameterTypes.map { t ->
            when (t) {
                ByteArray::class.java -> sig(f[2])
                DoubleArray::class.java -> nums(given[next++])
                else -> nums(given[next++])[0]
            }
        }.toTypedArray()
        var result: Any? = null
        var thrown: AlgebrasException? = null
        try {
            result = m.invoke(null, *call)
        } catch (e: java.lang.reflect.InvocationTargetException) {
            thrown = e.cause as? AlgebrasException ?: throw e
        }
        rows++
        done.add(camel(f[0]))
        if (f[4] != "-") {
            val want = f[4].split(":")
            val kind = if (want[0] == "NoValue") ErrorKind.NO_VALUE else ErrorKind.INVALID_INPUT
            check(thrown != null && thrown.kind() == kind) { "$id: expected ${f[4]} got $thrown" }
            if (want.size > 1) check(thrown!!.field() == want[1]) { "$id: field ${thrown.field()} not ${want[1]}" }
            continue
        }
        check(thrown == null) { "$id: unexpected $thrown" }
        val got = if (result is DoubleArray) result else doubleArrayOf((result as Number).toDouble())
        val o = nums(f[5])
        val scale = nums(f[6])
        val k = f[7].toDouble()
        check(got.size == o.size) { "$id: length ${got.size} not ${o.size}" }
        for (i in got.indices) {
            val bound = k * EPS * scale[i]
            check(Math.abs(got[i] - o[i]) <= bound) { "$id[$i]: ${got[i]} not ${o[i]}" }
        }
    }
    check(rows > 0) { "the data file has no row" }
    println("replayed $rows rows of values.tsv in double")
}

private fun gammas(s: String): ByteArray = s.split(" ").map { it.toByte() }.toByteArray()

private fun vec(s: String): DoubleArray = s.split(" ").map { it.toDouble() }.toDoubleArray()

private fun near(got: DoubleArray, want: DoubleArray, tol: Double, what: String) {
    for (i in want.indices) check(Math.abs(got[i] - want[i]) <= tol) { "$what[$i]: ${got[i]} not ${want[i]}" }
}

private fun replayLarge(done: MutableSet<String>) {
    var rows = 0
    for (line in text("tests/fixtures/large.tsv").lines()) {
        if (line.isEmpty() || line.startsWith("#") || line.startsWith("function\t")) continue
        val f = line.split("\t")
        val fn = f[0]
        if (fn == "large_work_len") {
            check(Algebras.largeWorkLen(1L shl f[1].toInt()) == f[6].toLong()) { "$fn ${f[1]}" }
        } else {
            val g = gammas(f[3])
            when (fn) {
                "large_fast_multiplication_count" ->
                    check(Algebras.largeFastMultiplicationCount(g) == f[6].toLong()) { fn }
                "large_multiplication_count" ->
                    check(Algebras.largeMultiplicationCount(g) == f[6].toLong()) { fn }
                "norm_large" -> {
                    val a = vec(f[4])
                    val want = f[6].toDouble()
                    check(Math.abs(Algebras.normLarge(g, a) - want) <= 1e-9) { "$fn double" }
                    check(Math.abs(Algebras.normLarge(g, a.toFloats()) - want) <= 1e-3) { "$fn float" }
                }
                "conj_large" -> {
                    val a = vec(f[4])
                    val want = vec(f[6])
                    near(Algebras.conjLarge(g, a), want, 1e-9, "$fn double")
                    near(Algebras.conjLarge(g, a.toFloats()).toDoubles(), want, 1e-3, "$fn float")
                }
                "mul_large", "mul_large_fast", "mul_large_direct" -> {
                    val a = vec(f[4])
                    val b = vec(f[5])
                    val want = vec(f[6])
                    val fa = a.toFloats()
                    val fb = b.toFloats()
                    val got = when (fn) {
                        "mul_large" -> Algebras.mulLarge(g, a, b) to Algebras.mulLarge(g, fa, fb)
                        "mul_large_fast" -> Algebras.mulLargeFast(g, a, b) to Algebras.mulLargeFast(g, fa, fb)
                        else -> Algebras.mulLargeDirect(g, a, b) to Algebras.mulLargeDirect(g, fa, fb)
                    }
                    near(got.first, want, 1e-9, "$fn double")
                    near(got.second.toDoubles(), want, 1e-3, "$fn float")
                }
                else -> error("unknown function $fn")
            }
        }
        done.add(camel(fn))
        rows++
    }
    check(rows > 0) { "the large data file has no row" }
    println("replayed $rows rows of large.tsv in double and float")
}

private fun DoubleArray.toFloats(): FloatArray = FloatArray(size) { this[it].toFloat() }

private fun FloatArray.toDoubles(): DoubleArray = DoubleArray(size) { this[it].toDouble() }

private fun replay() {
    val done = mutableSetOf<String>()
    replayValues(done)
    replayLarge(done)
    replayEuler(done)
    val all = Algebras::class.java.declaredMethods
        .filter { Modifier.isPublic(it.modifiers) && !it.isSynthetic }.map { it.name }.toSortedSet()
    for (name in all) {
        if (name !in done) {
            println("no replay data: $name (no row in tests/fixtures/values.tsv or large.tsv)")
        }
    }
}

/** Given the Euler fixtures, conversion preserves the angles and the gimbal flag. */
private fun replayEuler(done: MutableSet<String>) {
    val orders = listOf("xyz", "xzy", "yxz", "yzx", "zxy", "zyx", "xyx", "xzx", "yxy", "yzy", "zxz", "zyz")
    var rows = 0
    for (line in text("tests/fixtures/rotation.tsv").lines()) {
        val f = line.split("\t")
        if (!f[0].startsWith("from_euler_")) continue
        val order = orders.indexOf(f[0].removePrefix("from_euler_"))
        val q = Algebras.fromEuler(nums(f[1]), order)
        val expected = nums(f[2])
        val scale = nums(f[4])
        check(q.size == expected.size) { "${f[0]}: quaternion length" }
        for (i in q.indices) {
            check(Math.abs(q[i] - expected[i]) <= f[5].toDouble() * EPS * scale[i]) { "${f[0]}[$i]" }
        }
        val result = Algebras.toEuler(q, order)
        check(result.angles.size == 3 && !result.gimbal) { "${f[0]}: Euler result fields" }
        near(Algebras.rotationToMatrix(Algebras.fromEuler(result.angles, order)),
            Algebras.rotationToMatrix(q), 1e-12, "${f[0]} round trip")
        rows++
    }
    check(rows == orders.size) { "all twelve Euler orders replayed" }
    val locked = Algebras.toEuler(Algebras.fromEuler(doubleArrayOf(0.0, Math.PI / 2, 0.0), 0), 0)
    check(locked.gimbal && locked.angles.size == 3) { "gimbal lock survives the Java result conversion" }
    expectError(ErrorKind.INVALID_INPUT, "invalid Euler order") { Algebras.toEuler(doubleArrayOf(1.0, 0.0, 0.0, 0.0), -1) }
    done.addAll(listOf("fromEuler", "toEuler"))
    println("replayed $rows Euler rows and the gimbal lock case")
}

private fun expectError(kind: ErrorKind, what: String, call: () -> Unit): AlgebrasException {
    try {
        call()
    } catch (e: AlgebrasException) {
        check(e.kind() == kind) { "$what: kind ${e.kind()} not $kind" }
        return e
    }
    throw IllegalStateException("$what: no error")
}

private fun errors() {
    val complex = byteArrayOf(-1)
    val wrong = expectError(ErrorKind.INVALID_INPUT, "wrong length") {
        Algebras.mul(complex, doubleArrayOf(1.0), doubleArrayOf(1.0, 2.0))
    }
    check(wrong.field() == "a") { "field of a wrong length: ${wrong.field()}" }
    check(wrong.argumentPosition() >= 0 && wrong.message!!.isNotEmpty()) { "position and message" }
    val nan = expectError(ErrorKind.INVALID_INPUT, "NaN") {
        Algebras.commutator(complex, doubleArrayOf(1.0, 2.0), doubleArrayOf(Double.NaN, 1.0))
    }
    check(nan.field() == "b") { "field of NaN: ${nan.field()}" }
    expectError(ErrorKind.NO_VALUE, "inverse of zero") { Algebras.inverse(ByteArray(0), doubleArrayOf(0.0)) }
    val cross = expectError(ErrorKind.INVALID_INPUT, "cross7") { Algebras.cross7(DoubleArray(6), DoubleArray(7)) }
    check(cross.found().orElse(-1) == 6L) { "cross7 found: ${cross.found()}" }
    expectError(ErrorKind.INVALID_INPUT, "basis index") { Algebras.basisProduct(ByteArray(0), 5, 0) }
    val p = Algebras.mul(complex, doubleArrayOf(1.0, 2.0), doubleArrayOf(3.0, 4.0))
    check(p[0] == -5.0 && p[1] == 10.0) { "a call after an error works" }
    val bp = Algebras.basisProduct(complex, 1, 1)
    check(bp.sign == -1 && bp.index == 0L) { "e1 e1 = -e0 in the complex numbers" }
    val qd = Algebras.octonionDivRemRight(1, longArrayOf(10, 4, 2, 6, 0, 0, 0, 0), longArrayOf(4, 2, 0, 0, 0, 0, 0, 0))
    check(qd.quotient.toList() == listOf(5L, -1L, -1L, 3L, 0L, 0L, 0L, 0L)) { "division quotient" }
    check(Algebras.isZeroDivisorFloatIn(complex, "left", doubleArrayOf(1.0, 0.0)) != null) { "float test decides" }
    check(Algebras.version().isNotEmpty()) { "version" }
    println("errors: ok")
}

private fun page() {
    val page = text("kotlin/README.md")
    check(!page.contains("<!-- package: in preparation -->")) { "the page is marked as in preparation" }
    check(page.contains("<!-- functions:begin") && page.contains("<!-- functions:end -->")) { "table markers" }
    val names = Algebras::class.java.declaredMethods
        .filter { Modifier.isPublic(it.modifiers) && !it.isSynthetic }.map { it.name }.toSortedSet()
    for (n in names) check(page.contains("| `$n` |")) { "the function table has no line for $n" }
    for (c in tsvRows().keys) check(page.contains("`$c`")) { "the page does not name $c" }
    check(page.contains("```kotlin") && page.contains("```text")) { "the page has an example and its output" }
    println("page: ${names.size} table lines")
}

fun main(args: Array<String>) {
    when (val name = args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("unknown test $name: use coverage, replay, errors or page")
    }
}
