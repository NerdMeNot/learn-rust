import kotlinx.coroutines.*

fun main() = runBlocking {
    // CPU work on the shared pool of threads, like spawn + join().
    val sum = async(Dispatchers.Default) { (1L..10_000_000L).sum() }
    println("sum = ${sum.await()}")

    // An exception in async waits for await(), like Err from join().
    // supervisorScope keeps the failure from cancelling runBlocking too.
    supervisorScope {
        val bad = async(Dispatchers.Default) { error("worker failed") }
        try {
            bad.await()
        } catch (e: IllegalStateException) {
            println("await() threw: ${e.message}")
        }
    }

    // cancel() is a request: the loop stops because it checks isActive.
    var rounds = 0
    val job = launch(Dispatchers.Default) {
        while (isActive) rounds++
    }
    delay(50)
    job.cancelAndJoin()
    println("cancelled = ${job.isCancelled}, the loop ran: ${rounds > 0}")
}
