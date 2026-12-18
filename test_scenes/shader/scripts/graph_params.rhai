// Shader graph proof: the graph's parameters change by name from the script, like any project shader.
fn on_update(dt) {
    if this.t == () { this.t = 0.0; }
    this.t += dt;
    set_shader_param("dissolve", "amount", 0.5 + sin(this.t * 1.5) * 0.45);
    set_shader_param("rim", "rim", if sin(this.t) > 0.0 { "#4db8ff" } else { "#ff7a1a" });
}
