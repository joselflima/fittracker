class WeeklyWorkoutTemplate < ApplicationRecord
  WEEKDAYS = {
    1 => "Segunda-feira",
    2 => "Terça-feira",
    3 => "Quarta-feira",
    4 => "Quinta-feira",
    5 => "Sexta-feira",
    6 => "Sábado",
    0 => "Domingo"
  }.freeze

  belongs_to :user
  validates :weekday, inclusion: { in: WEEKDAYS.keys }
  validate :validate_exercise_names

  private

  def validate_exercise_names
    if !exercise_names.is_a?(Array) || exercise_names.empty?
      errors.add(:exercise_names, "Adicione pelo menos um exercício.")
    elsif exercise_names.any? { |name| !name.is_a?(String) || name.blank? || name.length > 100 }
      errors.add(:exercise_names, "Cada exercício deve ter um nome de até 100 caracteres.")
    elsif exercise_names.map(&:downcase).uniq.size != exercise_names.size
      errors.add(:exercise_names, "Use cada nome de exercício uma única vez na ficha.")
    end
  end
end
