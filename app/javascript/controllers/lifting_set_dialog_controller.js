import { Controller } from "@hotwired/stimulus"

export default class extends Controller {
  static targets = ["dialog", "title", "form", "exerciseField", "exercise"]

  open(event) {
    this.trigger = event.currentTarget
    const exercise = this.trigger.dataset.exercise

    this.formTarget.reset()
    this.titleTarget.textContent = exercise || "Adicionar exercício extra"
    this.exerciseFieldTarget.hidden = Boolean(exercise)
    this.exerciseTarget.value = exercise || ""

    this.dialogTarget.showModal()
    const firstField = exercise ? this.formTarget.elements.namedItem("lifting_set[reps]") : this.exerciseTarget
    firstField.focus()
  }

  close() {
    this.dialogTarget.close()
  }

  restoreFocus() {
    this.trigger?.focus()
  }
}
