class ProfilesController < ApplicationController
  def show
    @user = current_user
    @profile_inputs = {}
  end

  def update
    @user = current_user
    @profile_inputs = params.expect(profile: [ :display_name, :birth_date, *User::PROFILE_MEASURES ]).to_h

    saved = UpdateProfile.new(@user, @profile_inputs).call
    if saved
      redirect_to profile_path, notice: "Perfil atualizado.", status: :see_other
    else
      render :show, status: :unprocessable_entity
    end
  end
end
