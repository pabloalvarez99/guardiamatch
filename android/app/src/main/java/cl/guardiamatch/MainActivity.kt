package cl.guardiamatch

import android.app.Activity
import android.app.AlertDialog
import android.os.Bundle
import android.graphics.Color
import android.view.View
import android.widget.*
import org.json.JSONArray
import org.json.JSONObject
import cl.guardiamatch.data.ApiClient
import cl.guardiamatch.data.ApiException
import cl.guardiamatch.data.SessionStore
import java.util.concurrent.Executors

class MainActivity : Activity() {
    private val api = ApiClient()
    private val executor = Executors.newSingleThreadExecutor()
    private lateinit var content: LinearLayout
    private var page = "Guardias"
    private var generation = 0
    private var city = ""
    private var after = 0L
    private var shiftFilter = ""
    private var availableOnly = false
    private val token get() = SessionStore.token
    private val role get() = SessionStore.role
    private val base get() = getPreferences(0).getString("api", "http://10.0.2.2:8080")!!
    override fun onCreate(state: Bundle?) { super.onCreate(state); page = state?.getString("page") ?: "Guardias"; city=state?.getString("city") ?: ""; after=state?.getLong("after") ?: 0L; shiftFilter=state?.getString("shift") ?: ""; availableOnly=state?.getBoolean("available") ?: false; screen() }
    override fun onSaveInstanceState(out: Bundle) { out.putString("page", page); out.putString("city",city); out.putLong("after",after); out.putString("shift",shiftFilter); out.putBoolean("available",availableOnly); super.onSaveInstanceState(out) }
    override fun onDestroy() { executor.shutdownNow(); super.onDestroy() }
    private fun text(s: String, size: Float = 16f) = TextView(this).apply { text = s; textSize = size; setTextColor(Color.rgb(28,65,52)); setPadding(0,12,0,12) }
    private fun button(s: String, action: () -> Unit) = Button(this).apply { text = s; setOnClickListener { action() } }
    private fun layout() = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(24,16,24,16) }
    private fun screen() {
        generation++
        if(token == null) { loginScreen(); return }
        val root = layout(); root.setBackgroundColor(Color.rgb(244,248,245))
        root.setPadding(24,48,24,32)
        root.addView(text("◈ GuardiaMatch",28f)); root.addView(text("Piloto Android · cuenta $role",12f))
        val nav = LinearLayout(this)
        listOf("Guardias","Vacantes","Procesos").forEach { p -> nav.addView(button(p) { page=p; after=0; screen() },LinearLayout.LayoutParams(0,64,1f)) }
        root.addView(nav)
        if(role=="guard") root.addView(button("Mi perfil"){editProfile()})
        root.addView(button("Cerrar sesión") { request("/v1/auth/logout",JSONObject()) { SessionStore.clear(); screen() } })
        root.addView(button("Configurar conexión API") { connection() })
        if(page=="Guardias" || page=="Vacantes") { val input=EditText(this); input.hint="Filtrar ciudad"; input.setText(city); root.addView(input); root.addView(button("Buscar") {city=input.text.toString();after=0;screen()}) }
        if(page=="Guardias" || page=="Vacantes") {
            val shift=Spinner(this)
            shift.adapter=ArrayAdapter(this,android.R.layout.simple_spinner_dropdown_item,listOf("Todos los turnos","Día","Noche"))
            shift.setSelection(listOf("","Día","Noche").indexOf(shiftFilter).coerceAtLeast(0))
            root.addView(shift)
            val available=CheckBox(this).apply {text="Solo disponibles";isChecked=availableOnly}
            if(page=="Guardias") root.addView(available)
            root.addView(button("Aplicar filtros"){shiftFilter=if(shift.selectedItemPosition==0)"" else shift.selectedItem.toString();availableOnly=available.isChecked;after=0;screen()})
        }
        if(page=="Vacantes" && role=="company") root.addView(button("＋ Publicar vacante") { newJob() })
        content=layout()
        root.addView(ScrollView(this).apply { addView(content) },LinearLayout.LayoutParams(-1,0,1f))
        setContentView(root)
        val target=when(page){"Guardias"->"guards";"Vacantes"->"jobs";else->"applications"}
        request("/v1/$target?after=$after&limit=20"+(if(page!="Procesos") "&city="+java.net.URLEncoder.encode(city,"UTF-8")+"&shift="+java.net.URLEncoder.encode(shiftFilter,"UTF-8") else "")+(if(page=="Guardias" && availableOnly)"&available=true" else "")) { raw -> render(JSONArray(raw)) }
    }
    private fun request(path:String, body:JSONObject?=null, done:(String)->Unit) {
        val version=generation
        val requestToken=token
        val endpoint=base
        content.removeAllViews(); content.addView(text("Conectando…"))
        executor.execute {
            try {
                val response = api.execute(endpoint,path,requestToken,body)
                runOnUiThread { if(!isDestroyed && generation==version) { try {done(response)}catch(e:Exception){showError("Respuesta inválida del servidor")} } }
            } catch(e:Exception) {
                runOnUiThread {
                    if(!isDestroyed && generation==version) {
                        if(e is ApiException && e.status==401 && requestToken!=null) {SessionStore.clear();screen()}
                        else showError(e.message?:"Sin conexión")
                    }
                }
            }
        }
    }
    private fun showError(message:String){content.removeAllViews();content.addView(text("No se pudo completar la operación.\n$message"));content.addView(button("Reintentar"){screen()})}
    private fun render(rows:JSONArray) {
        content.removeAllViews();var count=0
        for(i in 0 until rows.length()){
            val r=rows.getJSONObject(i)
            count++
            val card=layout();card.setBackgroundColor(Color.WHITE)
            card.addView(text(r.optString("name",r.optString("title")),21f))
            when(page){
                "Guardias"->{card.addView(text("${r.getString("city")} · ${r.getInt("experience")} años · ${r.getString("shift")}"));card.addView(text("Acreditación pendiente. Sin revisión documental.",12f));card.addView(button("Ver perfil"){AlertDialog.Builder(this).setTitle(r.getString("name")).setMessage("Experiencia: ${r.getInt("experience")} años\nCiudad: ${r.getString("city")}\nTurno: ${r.getString("shift")}\n\nPerfil sin verificación documental.").setPositiveButton("Cerrar",null).show()})}
                "Vacantes"->{card.addView(text("${r.getString("city")} · ${r.getString("shift")}\n$ ${r.getInt("salary")} / mes"));if(role=="guard") card.addView(button("Postular"){request("/v1/applications",JSONObject().put("job_id",r.getLong("id"))){page="Procesos";after=0;screen()}})}
                else->{
                    card.addView(text("${r.getString("title")}\n${r.getString("status")}"))
                    val status=r.getString("status")
                    val options=if(role=="guard") {
                        if(status in listOf("Interés confirmado","Entrevista","Documentación")) listOf("Retirada") else emptyList()
                    } else when(status) {
                        "Interés confirmado"->listOf("Entrevista","Rechazada")
                        "Entrevista"->listOf("Documentación","Rechazada")
                        "Documentación"->listOf("Rechazada")
                        else->emptyList()
                    }
                    if(options.isNotEmpty())card.addView(button("Actualizar proceso"){
                        AlertDialog.Builder(this).setTitle("Siguiente etapa").setItems(options.toTypedArray()){_,i->
                            AlertDialog.Builder(this).setMessage("¿Cambiar el proceso a ${options[i]}?").setNegativeButton("Cancelar",null).setPositiveButton("Confirmar"){_,_->
                                request("/v1/applications/${r.getLong("id")}/status",JSONObject().put("status",options[i]).put("version",r.getInt("version"))){screen()}
                            }.show()
                        }.show()
                    })
                }
            }
            content.addView(card);content.addView(View(this),LinearLayout.LayoutParams(1,20))
        }
        if(count==0)content.addView(text("No hay resultados."))
        if(after>0)content.addView(button("Volver al inicio"){after=0;screen()})
        if(rows.length()==20)content.addView(button("Siguiente página"){after=rows.getJSONObject(rows.length()-1).getLong("id");screen()})
    }
    private fun editProfile() {
        request("/v1/profile") { raw ->
            val profile=JSONObject(raw)
            val box=layout()
            fun field(label:String,value:String)=EditText(this).apply{hint=label;setText(value);box.addView(this)}
            val name=field("Nombre",profile.getString("name"))
            val location=field("Ciudad",profile.getString("city"))
            val experience=field("Años de experiencia",profile.getInt("experience").toString()).apply{inputType=2}
            val bio=field("Descripción profesional",profile.getString("bio"))
            val shift=Spinner(this);shift.adapter=ArrayAdapter(this,android.R.layout.simple_spinner_dropdown_item,listOf("Día","Noche"));shift.setSelection(if(profile.getString("shift")=="Noche")1 else 0);box.addView(shift)
            val available=CheckBox(this).apply{text="Disponible para trabajar";isChecked=profile.getBoolean("available")};box.addView(available)
            val dialog=AlertDialog.Builder(this).setTitle("Mi perfil profesional").setView(ScrollView(this).apply{addView(box)}).setPositiveButton("Guardar",null).setNegativeButton("Cancelar"){_,_->screen()}.setOnCancelListener{screen()}.create()
            dialog.setOnShowListener{dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener{
                val years=experience.text.toString().toIntOrNull()
                if(name.text.isBlank()||location.text.isBlank()||years==null||years !in 0..70){Toast.makeText(this,"Revisa los campos y años de experiencia",Toast.LENGTH_LONG).show();return@setOnClickListener}
                dialog.dismiss()
                request("/v1/profile",JSONObject().put("name",name.text.toString()).put("city",location.text.toString()).put("experience",years).put("bio",bio.text.toString()).put("shift",shift.selectedItem.toString()).put("available",available.isChecked)){screen()}
            }}
            dialog.show()
        }
    }
    private fun loginScreen(register:Boolean=false) {
        val root=layout()
        root.setPadding(24,60,24,24)
        root.addView(text("◈ GuardiaMatch",28f))
        root.addView(text(if(register) "Crea tu cuenta" else "Bienvenido de nuevo",22f))
        fun field(h:String)=EditText(this).apply {hint=h;root.addView(this)}
        val email=field("Correo"); email.inputType=33
        val password=field("Contraseña (mínimo 12 caracteres)");password.inputType=129
        val name=if(register) field("Nombre del profesional o empresa") else null
        val location=if(register) field("Ciudad") else null
        val roles=Spinner(this)
        if(register){roles.adapter=ArrayAdapter(this,android.R.layout.simple_spinner_dropdown_item,listOf("Guardia","Empresa"));root.addView(roles)}
        root.addView(button(if(register) "Registrarme" else "Ingresar") {
            val body=JSONObject().put("email",email.text.toString()).put("password",password.text.toString())
            if(register)body.put("name",name!!.text.toString()).put("city",location!!.text.toString()).put("role",if(roles.selectedItemPosition==0)"guard" else "company")
            request(if(register) "/v1/auth/register" else "/v1/auth/login",body){raw->
                val result=JSONObject(raw);SessionStore.establish(result.getString("token"),result.getString("role"));page="Vacantes";after=0;screen()
            }
        })
        root.addView(button(if(register) "Ya tengo cuenta" else "Crear cuenta") {generation++;loginScreen(!register)})
        root.addView(button("Configurar conexión API"){connection()})
        content=layout();root.addView(content)
        setContentView(ScrollView(this).apply{addView(root)})
    }
    private fun connection(){val input=EditText(this);input.setText(base);AlertDialog.Builder(this).setTitle("API de desarrollo").setView(input).setMessage("Emulador: http://10.0.2.2:8080\nUSB con adb reverse: http://127.0.0.1:8080").setPositiveButton("Guardar"){_,_->val value=input.text.toString().trim().trimEnd('/');if(value.startsWith("http://")||value.startsWith("https://")){SessionStore.clear();getPreferences(0).edit().putString("api",value).apply();screen()}else Toast.makeText(this,"URL inválida",Toast.LENGTH_LONG).show()}.setNegativeButton("Cancelar",null).show()}
    private fun newJob(){
        val box=layout()
        fun field(h:String)=EditText(this).apply{hint=h;box.addView(this)}
        val title=field("Cargo");val location=field("Ciudad");val salary=field("Sueldo mensual CLP");salary.inputType=2
        val shift=Spinner(this);shift.adapter=ArrayAdapter(this,android.R.layout.simple_spinner_dropdown_item,listOf("Día","Noche"));box.addView(shift)
        val dialog=AlertDialog.Builder(this).setTitle("Nueva vacante").setView(box).setPositiveButton("Publicar",null).setNegativeButton("Cancelar",null).create()
        dialog.setOnShowListener{dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener{
            val amount=salary.text.toString().toIntOrNull()
            if(title.text.isBlank()||location.text.isBlank()||amount==null||amount<=0){Toast.makeText(this,"Completa los campos con un sueldo válido",Toast.LENGTH_LONG).show();return@setOnClickListener}
            dialog.dismiss()
            request("/v1/jobs",JSONObject().put("title",title.text.toString()).put("city",location.text.toString()).put("salary",amount).put("shift",shift.selectedItem.toString())){screen()}
        }};dialog.show()
    }
}
