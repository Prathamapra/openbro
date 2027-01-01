package dev.openbro.browser

import android.graphics.Color
import android.os.Bundle
import android.view.KeyEvent
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.LinearLayout
import androidx.activity.OnBackPressedCallback
import androidx.appcompat.app.AppCompatActivity
import org.mozilla.geckoview.AllowOrDeny
import org.mozilla.geckoview.GeckoResult
import org.mozilla.geckoview.GeckoRuntime
import org.mozilla.geckoview.GeckoRuntimeSettings
import org.mozilla.geckoview.GeckoSession
import org.mozilla.geckoview.GeckoView

class MainActivity : AppCompatActivity() {
    private lateinit var geckoView: GeckoView
    private lateinit var session: GeckoSession
    private lateinit var addressBar: EditText
    private var currentUrl: String = "https://duckduckgo.com/"

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(Color.parseColor("#0b0e13"))
        }

        val topBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(24, 20, 24, 20)
            setBackgroundColor(Color.parseColor("#0e1116"))
        }

        val logo = OpenBroLogoView(this).apply {
            layoutParams = LinearLayout.LayoutParams(96, 96).apply { rightMargin = 20 }
            setOnClickListener {
                currentUrl = "https://duckduckgo.com/"
                addressBar.setText(currentUrl)
                session.loadUri(currentUrl)
            }
        }

        addressBar = EditText(this).apply {
            layoutParams = LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f)
            hint = "Search or enter URL"
            setTextColor(Color.parseColor("#eef1f6"))
            setHintTextColor(Color.parseColor("#7d8696"))
            setSingleLine(true)
            imeOptions = EditorInfo.IME_ACTION_GO
            setOnEditorActionListener { _, actionId, event ->
                if (actionId == EditorInfo.IME_ACTION_GO || event?.keyCode == KeyEvent.KEYCODE_ENTER) {
                    navigate(text.toString())
                    true
                } else false
            }
        }

        topBar.addView(logo)
        topBar.addView(addressBar)

        geckoView = GeckoView(this).apply {
            layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f)
        }

        val settings = GeckoRuntimeSettings.Builder()
            .globalPrivacyControlEnabled(true)
            .javaScriptEnabled(true)
            .build()

        val runtime = GeckoRuntime.create(this, settings)
        session = GeckoSession()
        session.navigationDelegate = object : GeckoSession.NavigationDelegate {
            override fun onLoadRequest(
                session: GeckoSession,
                request: GeckoSession.NavigationDelegate.LoadRequest
            ): GeckoResult<AllowOrDeny> {
                val uri = request.uri
                if (OpenBroCoreBridge.shouldBlockHost(uri, currentUrl)) {
                    return GeckoResult.fromValue(AllowOrDeny.DENY)
                }
                val cleaned = OpenBroCoreBridge.stripTrackingParams(uri)
                if (cleaned != uri) {
                    currentUrl = cleaned
                    addressBar.setText(cleaned)
                    session.loadUri(cleaned)
                    return GeckoResult.fromValue(AllowOrDeny.DENY)
                }
                currentUrl = uri
                return GeckoResult.fromValue(AllowOrDeny.ALLOW)
            }
        }
        session.open(runtime)
        geckoView.setSession(session)

        root.addView(topBar)
        root.addView(geckoView)
        setContentView(root)

        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                session.goBack()
            }
        })

        addressBar.setText(currentUrl)
        session.loadUri(currentUrl)
    }

    private fun navigate(raw: String) {
        val trimmed = raw.trim()
        val url = when {
            trimmed.startsWith("http://") || trimmed.startsWith("https://") -> trimmed
            trimmed.contains(".") && !trimmed.contains(" ") -> "https://$trimmed"
            else -> "https://duckduckgo.com/?q=$trimmed"
        }
        val cleaned = OpenBroCoreBridge.stripTrackingParams(url)
        currentUrl = cleaned
        addressBar.setText(cleaned)
        session.loadUri(cleaned)
    }
}
