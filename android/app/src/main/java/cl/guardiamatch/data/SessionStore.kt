package cl.guardiamatch.data

/**
 * Process-local session: survives Activity recreation, never written to disk.
 * A process restart still requires login. Switching API origins clears it.
 */
object SessionStore {
    var token: String? = null
        private set
    var role: String = ""
        private set
    fun establish(token: String, role: String) {
        this.token = token
        this.role = role
    }
    fun clear() {
        token = null
        role = ""
    }
}
