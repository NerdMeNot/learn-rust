// The Kotlin side of the habits on the porting page.
fun main() {
    try {
        println("\" 3\".toInt(): " + " 3".toInt())
    } catch (e: NumberFormatException) {
        println("\" 3\".toInt() throws: $e")
    }
}
