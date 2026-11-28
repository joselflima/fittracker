class LiftingSetsController < ApplicationController
  def create
    workout_id = params[:workout_id]
    attributes = params.expect(lifting_set: [ :exercise, :reps, :weight ])

    saved = AddLiftingSet.new(
      user: current_user,
      workout_id: workout_id,
      exercise: attributes[:exercise],
      reps: attributes[:reps],
      weight: attributes[:weight]
    ).call

    flash[saved ? :notice : :alert] = saved ? "Série registrada." : "Confira o exercício, as repetições e a carga do treino em andamento."
    redirect_to workout_path(workout_id), status: :see_other
  end
end
