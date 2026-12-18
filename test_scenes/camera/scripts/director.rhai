// Prova das cameras: a timeline passa por "lado" (2 s) e "alto" (4,5 s) e devolve as prioridades (6,5 s);
// a bomba treme a camera (7 s), a prioridade leva para "lado" (8 s) e, solta, o personagem entra na zona de "portao" (10 s).
fn on_update(dt) {
  let t = time();
  if t > 1.5 && this.a == () { this.a = 1; set_var("casa_transparente", camera_info().see_through); set_var("casa_live", camera_info().live); }
  if t > 3.5 && this.b == () { this.b = 1; set_var("lado_live", camera_info().live); set_var("lado_x", position("camera").x); set_var("lado_transparente", camera_info().see_through); }
  if t > 5.5 && this.c == () { this.c = 1; set_var("alto_live", camera_info().live); set_var("alto_y", position("camera").y); }
  if t > 6.9 && this.d == () { this.d = 1; set_var("volta_live", camera_info().live); shake_at("bomba", "explosion", 25); }
  if t > 7.05 && this.e == () { this.e = 1; set_var("tremeu", camera_info().shake); }
  if t > 8.0 && this.f == () { this.f = 1; camera_priority("lado", 50); }
  if t > 9.5 && this.g == () { this.g = 1; set_var("prioridade_live", camera_info().live); set_var("prioridade_transparente", camera_info().see_through); }
  if t > 10.0 && this.h == () { this.h = 1; camera_priority("lado", 0); set_var("ir_zona", true); }
  if t > 11.5 && this.i == () { this.i = 1; set_var("zona_live", camera_info().live); }
}
