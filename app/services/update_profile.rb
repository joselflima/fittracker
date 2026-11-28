class UpdateProfile
  def initialize(user, attributes)
    @user = user
    @attributes = attributes
  end

  def call
    # SQL debug logs can include inline values when prepared statements are disabled.
    User.logger.silence(Logger::INFO) do
      @user.update(normalized_attributes)
    end
  end

  private

  def normalized_attributes
    attributes = @attributes.dup

    User::PROFILE_MEASURES.each do |field|
      value = attributes[field]
      attributes[field] = value.strip.tr(",", ".") if value.is_a?(String)
    end

    attributes
  end
end
