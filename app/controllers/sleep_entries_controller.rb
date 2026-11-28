class SleepEntriesController < ApplicationController
  def create
    RegisterSleep.new(user: current_user, hours: params[:hours], minutes: params[:minutes]).call
    redirect_to root_path, notice: "Sono registrado.", status: :see_other
  rescue RegisterSleep::InvalidDuration
    redirect_to root_path, alert: "Confira as horas e os minutos de sono.", status: :see_other
  end
end
