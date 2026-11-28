class RegisterSleep
  class InvalidDuration < StandardError
  end

  def initialize(user:, hours: nil, minutes: nil)
    @user = user
    @hours = hours
    @minutes = minutes
  end

  def call
    hours = Integer(@hours.to_s, exception: false)
    minutes = Integer(@minutes.to_s, exception: false)

    unless hours&.between?(0, 24) && minutes&.between?(0, 59) && hours * 60 + minutes <= 1440
      raise InvalidDuration, "Informe uma duração de sono de até 24 horas"
    end

    @user.with_lock do
      @user.sleep_entries.find_or_initialize_by(day: Date.current).update!(minutes: hours * 60 + minutes)
    end
  end
end
