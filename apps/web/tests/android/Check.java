package com.kenrori.testexchange;
import android.app.Activity;
import android.os.Bundle;
import android.webkit.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import org.json.JSONTokener;

// Only installed on a fresh test AVD. No internet or storage permissions.
public class Check extends Activity {
    private WebView view;
    private String asset(String file) throws IOException {
        try (BufferedReader reader = new BufferedReader(new InputStreamReader(getAssets().open(file),StandardCharsets.UTF_8))) {
            StringBuilder text = new StringBuilder();
            for(String line; (line=reader.readLine())!=null;) text.append(line).append('\n');
            return text.toString().trim();
        }
    }
    private void poll() {
        view.evaluateJavascript("window.testResult || null", value -> {
            if (value == null || value.equals("null")) {
                view.postDelayed(this::poll, 200);
                return;
            }
            try (FileOutputStream file = openFileOutput("returned.json",MODE_PRIVATE)) {
                String json = (String)new JSONTokener(value).nextValue();
                file.write(json.getBytes(StandardCharsets.UTF_8));
                file.getFD().sync();
            } catch(Exception e) {throw new RuntimeException(e);}
        });
    }
    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        view = new WebView(this);
        setContentView(view);
        view.getSettings().setJavaScriptEnabled(true);
        view.getSettings().setDomStorageEnabled(true);
        view.getSettings().setAllowFileAccess(false);
        view.setWebViewClient(new WebViewClient(){
            @Override public WebResourceResponse shouldInterceptRequest(WebView v,WebResourceRequest r){
                String path=r.getUrl().getPath();
                if (path==null || !path.matches("/(index.html|style.css|app.js|icon.svg|app.webmanifest|sw.js)"))
                    return new WebResourceResponse("text/plain","UTF-8",null);
                String mime=path.endsWith(".html")?"text/html":path.endsWith(".css")?"text/css":path.endsWith(".svg")?"image/svg+xml":path.endsWith(".js")?"application/javascript":"application/json";
                try {return new WebResourceResponse(mime,"UTF-8",getAssets().open(path.substring(1)));}
                catch(IOException e){throw new RuntimeException(e);}
            }
            @Override public void onPageFinished(WebView v,String url) {
                try {
                    String flow=asset("flow.js").replaceFirst(";$","");
                    String js="(async function(){try{window.testResult=JSON.stringify(await ("+flow+")("+asset("pc.json")+"));}catch(e){window.testResult=JSON.stringify({failure:String(e)})}})()";
                    v.evaluateJavascript(js,null);
                    poll();
                } catch(IOException e) {throw new RuntimeException(e);}
            }
        });
        view.loadUrl("https://appassets.androidplatform.net/index.html");
    }
}
