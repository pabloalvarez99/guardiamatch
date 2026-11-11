package cl.guardiamatch.data

import org.junit.After
import org.junit.Assert.*
import org.junit.Test

class SessionStoreTest {
    @After fun cleanup() = SessionStore.clear()

    @Test fun logoutClearsRoleAndToken() {
        SessionStore.establish("first", "company")
        SessionStore.clear()
        assertNull(SessionStore.token)
        assertEquals("", SessionStore.role)
    }

    @Test fun newAccountReplacesPreviousIdentity() {
        SessionStore.establish("first", "company")
        SessionStore.establish("second", "guard")
        assertEquals("second", SessionStore.token)
        assertEquals("guard", SessionStore.role)
    }
}
